package io.github.adrielfig.eskop;

import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Intent;
import android.os.IBinder;
import android.os.PowerManager;
import android.os.SystemClock;

/** Keeps Eskop connected while it is not on the screen, which Android only allows with a notice. */
public final class ConnectedService extends Service {
    private static final String CONNECTED = "connected";
    private static final int CHECK_EVERY = 10 * 60 * 1000;
    private static final int TIME_TO_CHECK = 40_000;

    /** What the notice says, or null while there is none. */
    static String shown;

    @Override
    public int onStartCommand(Intent intent, int flags, int id) {
        try {
            startForeground(2, notice());
        } catch (IllegalStateException e) { // Android started it again, but does not allow it now
            stopSelf();
            return START_NOT_STICKY;
        }
        shown = Eskop.notice;
        // While the phone sleeps, a connection that broke would not be noticed.
        getSystemService(PowerManager.class)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "eskop:check")
            .acquire(TIME_TO_CHECK);
        Eskop.refresh();
        getSystemService(AlarmManager.class).setAndAllowWhileIdle(
            AlarmManager.ELAPSED_REALTIME_WAKEUP, SystemClock.elapsedRealtime() + CHECK_EVERY, nextCheck());
        return START_STICKY;
    }

    @Override
    public void onDestroy() {
        shown = null;
        getSystemService(AlarmManager.class).cancel(nextCheck());
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    private PendingIntent nextCheck() {
        return PendingIntent.getForegroundService(
            this, 0, new Intent(this, ConnectedService.class), PendingIntent.FLAG_IMMUTABLE);
    }

    private Notification notice() {
        getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel(
            CONNECTED, Eskop.notice, NotificationManager.IMPORTANCE_LOW));
        Intent window = new Intent(this, MainActivity.class);
        return new Notification.Builder(this, CONNECTED)
            .setSmallIcon(R.drawable.owl)
            .setContentTitle(Eskop.notice)
            .setContentIntent(PendingIntent.getActivity(this, 0, window, PendingIntent.FLAG_IMMUTABLE))
            .setOngoing(true)
            .build();
    }
}
