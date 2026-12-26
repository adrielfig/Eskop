package io.github.adrielfig.eskop;

import android.app.Application;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.job.JobInfo;
import android.app.job.JobScheduler;
import android.content.ComponentName;
import android.content.Intent;
import android.content.res.Configuration;
import android.net.ConnectivityManager;
import android.net.DnsResolver;
import android.net.Uri;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.provider.Settings;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.webkit.MimeTypeMap;
import android.widget.Toast;
import java.security.KeyStore;
import java.util.Arrays;
import java.util.Locale;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.TimeUnit;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/** What Rust and Android ask each other. The other side is in src/shell/android.rs. */
public final class Eskop extends Application {
    private static final String NEW_MAIL = "new-mail";
    private static final int EVERY_15_MINUTES = 15 * 60 * 1000; // the least that Android allows
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static Eskop app;

    /** The window, while there is one. */
    static MainActivity activity;

    /** What the notice of `ConnectedService` says, or empty if the person does not want it. */
    static String notice = "";

    // Answered by Rust, always in the main thread

    static native void start(String folder);
    static native void openPage();
    static native void closePage();
    static native void catchUp();
    static native void refresh();
    static native void restyle();
    static native void receive(String command);
    static native void agree();
    static native void addFiles(String[] paths);
    static native void useBackground(String path);
    /** Fills in the type and the rules, and returns the contents. */
    static native byte[] respond(String path, String query, String[] headers);

    @Override
    public void onCreate() {
        super.onCreate();
        app = this;
        System.loadLibrary("eskop");
        NotificationChannel channel = new NotificationChannel(
            NEW_MAIL, "Eskop", NotificationManager.IMPORTANCE_DEFAULT);
        getSystemService(NotificationManager.class).createNotificationChannel(channel);
        JobInfo job = new JobInfo.Builder(1, new ComponentName(this, MailService.class))
            .setPeriodic(EVERY_15_MINUTES)
            .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
            .setPersisted(true)
            .build();
        JobScheduler jobs = getSystemService(JobScheduler.class);
        if (jobs.getPendingJob(1) == null) jobs.schedule(job);
        start(getFilesDir().getPath());
    }

    @Override
    public void onConfigurationChanged(Configuration configuration) {
        super.onConfigurationChanged(configuration);
        restyle();
    }

    // Called by Rust, some of them from other threads

    static void wake() {
        MAIN.post(Eskop::catchUp);
    }

    static void run(String script) {
        if (activity != null) activity.page.evaluateJavascript(script, null);
    }

    static void load(String address) {
        if (activity != null) activity.page.loadUrl(address);
    }

    static boolean isInFront() {
        return activity != null && activity.hasWindowFocus();
    }

    static void ask(String question) {
        if (activity != null) activity.ask(question);
    }

    static void pickFiles() {
        if (activity != null) activity.pickFiles(false);
    }

    static void pickImage() {
        if (activity != null) activity.pickFiles(true);
    }

    static void zoom(int percent) {
        if (activity != null) activity.page.setInitialScale(Math.round(percent * density()));
    }

    static void paint(int color, boolean isDark) {
        if (activity != null) activity.paint(0xff000000 | color, isDark);
    }

    static void say(String text) {
        MAIN.post(() -> Toast.makeText(app, text, Toast.LENGTH_LONG).show());
    }

    private static float density() {
        return app.getResources().getDisplayMetrics().density;
    }

    static void open(String address) {
        Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(address));
        try {
            app.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        } catch (android.content.ActivityNotFoundException e) {
            // no app for this kind of address
        }
    }

    static void announce(String title, String text, String account) {
        Intent intent = new Intent(app, MainActivity.class);
        Notification notification = new Notification.Builder(app, NEW_MAIL)
            .setSmallIcon(R.drawable.owl)
            .setContentTitle(title)
            .setContentText(text)
            .setSubText(account)
            .setContentIntent(PendingIntent.getActivity(app, 0, intent, PendingIntent.FLAG_IMMUTABLE))
            .setAutoCancel(true)
            .build();
        app.getSystemService(NotificationManager.class).notify(account, 1, notification);
    }

    static void keepConnected(String text) {
        notice = text;
        if (text.isEmpty()) app.stopService(new Intent(app, ConnectedService.class));
        else stayConnected();
    }

    static void stayConnected() {
        if (notice.isEmpty() || notice.equals(ConnectedService.shown)) return;
        try {
            app.startForegroundService(new Intent(app, ConnectedService.class));
        } catch (IllegalStateException e) {
            // Android does not allow it now. The next time that the window opens, it does.
        }
    }

    /** Without this permission, Android may stop the service to save battery. */
    static void askToRunAlways() {
        PowerManager power = app.getSystemService(PowerManager.class);
        if (activity == null || power.isIgnoringBatteryOptimizations(app.getPackageName())) return;
        Uri self = Uri.fromParts("package", app.getPackageName(), null);
        try {
            activity.startActivity(new Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, self));
        } catch (android.content.ActivityNotFoundException e) {
            // this phone does not have the question
        }
    }

    static boolean isDark() {
        int mode = app.getResources().getConfiguration().uiMode;
        return (mode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
    }

    static String language() {
        return Locale.getDefault().toLanguageTag();
    }

    static String downloads() {
        return Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS).getPath();
    }

    static String typeOf(String extension) {
        return MimeTypeMap.getSingleton().getMimeTypeFromExtension(extension);
    }

    /** The answer of the DNS server about who receives the mail of a domain. */
    static byte[] askMailServer(String domain) {
        CompletableFuture<byte[]> found = new CompletableFuture<>();
        int receivesMail = 15;
        DnsResolver.getInstance().rawQuery(
            app.getSystemService(ConnectivityManager.class).getActiveNetwork(),
            domain, DnsResolver.CLASS_IN, receivesMail, DnsResolver.FLAG_EMPTY,
            Runnable::run, null,
            new DnsResolver.Callback<byte[]>() {
                @Override
                public void onAnswer(byte[] answer, int code) {
                    found.complete(answer);
                }

                @Override
                public void onError(DnsResolver.DnsException error) {
                    found.complete(null);
                }
            });
        try {
            return found.get(10, TimeUnit.SECONDS);
        } catch (Exception e) {
            return null;
        }
    }

    /** Encrypts with a key that never leaves the safe of the phone. Null if it could not. */
    static byte[] encrypt(byte[] text) {
        try {
            Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
            cipher.init(Cipher.ENCRYPT_MODE, key());
            byte[] hidden = cipher.doFinal(text);
            byte[] secret = Arrays.copyOf(cipher.getIV(), 12 + hidden.length);
            System.arraycopy(hidden, 0, secret, 12, hidden.length);
            return secret;
        } catch (Exception e) {
            return null;
        }
    }

    static byte[] decrypt(byte[] secret) {
        try {
            Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
            cipher.init(Cipher.DECRYPT_MODE, key(), new GCMParameterSpec(128, secret, 0, 12));
            return cipher.doFinal(secret, 12, secret.length - 12);
        } catch (Exception e) {
            return null;
        }
    }

    private static synchronized SecretKey key() throws Exception {
        KeyStore safe = KeyStore.getInstance("AndroidKeyStore");
        safe.load(null);
        SecretKey key = (SecretKey) safe.getKey("passwords", null);
        if (key != null) return key;
        int uses = KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT;
        KeyGenerator generator = KeyGenerator.getInstance("AES", "AndroidKeyStore");
        generator.init(new KeyGenParameterSpec.Builder("passwords", uses)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build());
        return generator.generateKey();
    }
}
