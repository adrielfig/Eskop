package io.github.adrielfig.eskop;

import android.Manifest;
import android.app.Activity;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.Intent;
import android.database.Cursor;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.view.View;
import android.view.WindowInsets;
import android.webkit.JavascriptInterface;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import android.window.OnBackInvokedDispatcher;
import java.io.ByteArrayInputStream;
import java.io.File;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.FutureTask;
import java.util.concurrent.TimeUnit;

/** The window: a page that Rust writes. */
public final class MainActivity extends Activity {
    private static final String HOST = "eskop.localhost";
    private static final int FILES = 1;
    private static final int IMAGE = 2;

    WebView page;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        page = new WebView(this);
        WebSettings settings = page.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setAllowContentAccess(false);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        settings.setTextZoom(100); // Eskop has a setting for the size of the text
        page.addJavascriptInterface(this, "ipc");
        page.setWebViewClient(new Client());

        FrameLayout place = new FrameLayout(this);
        place.addView(page);
        place.setOnApplyWindowInsetsListener(MainActivity::avoidBarsAndKeyboard);
        setContentView(place);

        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::goBack);
            requestPermissions(new String[] {Manifest.permission.POST_NOTIFICATIONS}, 0);
        }
        if (Eskop.activity != null) Eskop.closePage(); // Android made this one before ending the last
        Eskop.activity = this;
        Eskop.openPage();
    }

    @Override
    protected void onDestroy() {
        if (Eskop.activity == this) {
            Eskop.activity = null;
            Eskop.closePage();
        }
        page.destroy();
        super.onDestroy();
    }

    private static WindowInsets avoidBarsAndKeyboard(View place, WindowInsets insets) {
        int covered = WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout()
            | WindowInsets.Type.ime();
        Insets edges = insets.getInsets(covered);
        place.setPadding(edges.left, edges.top, edges.right, edges.bottom);
        return WindowInsets.CONSUMED;
    }

    /** The color behind the bars of the phone. */
    void paint(int color, boolean isDark) {
        getWindow().getDecorView().setBackgroundColor(color);
        page.setBackgroundColor(color);
        int bars = android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
            | android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
        getWindow().getInsetsController().setSystemBarsAppearance(isDark ? 0 : bars, bars);
    }

    @Override
    public void onBackPressed() { // before Android 13
        goBack();
    }

    private void goBack() {
        page.evaluateJavascript("goBack()", wentBack -> {
            if (!"true".equals(wentBack)) moveTaskToBack(true);
        });
    }

    @JavascriptInterface
    public void postMessage(String command) {
        runOnUiThread(() -> Eskop.receive(command));
    }

    void ask(String question) {
        new AlertDialog.Builder(this)
            .setMessage(question)
            .setPositiveButton(android.R.string.ok, (dialog, button) -> Eskop.agree())
            .setNegativeButton(android.R.string.cancel, null)
            .show();
    }

    void pickFiles(boolean onlyImage) {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType(onlyImage ? "image/*" : "*/*")
            .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, !onlyImage);
        startActivityForResult(intent, onlyImage ? IMAGE : FILES);
    }

    @Override
    protected void onActivityResult(int request, int result, Intent answer) {
        if (result != RESULT_OK || answer == null) return;
        List<Uri> picked = new ArrayList<>();
        ClipData many = answer.getClipData();
        if (many == null) {
            picked.add(answer.getData());
        } else {
            for (int i = 0; i < many.getItemCount(); i++) picked.add(many.getItemAt(i).getUri());
        }
        new Thread(() -> {
            String[] paths = picked.stream().map(this::copy).filter(p -> p != null).toArray(String[]::new);
            runOnUiThread(() -> {
                if (request == FILES) Eskop.addFiles(paths);
                else if (paths.length > 0) Eskop.useBackground(paths[0]);
            });
        }).start();
    }

    /** Rust reads files, and what was picked may be somewhere else, such as in the cloud. */
    private String copy(Uri file) {
        String name = "file";
        try (Cursor details = getContentResolver().query(file, null, null, null, null)) {
            if (details != null && details.moveToFirst()) {
                name = details.getString(details.getColumnIndexOrThrow(OpenableColumns.DISPLAY_NAME));
            }
        }
        try (InputStream contents = getContentResolver().openInputStream(file)) {
            File folder = Files.createTempDirectory(getCacheDir().toPath(), "picked").toFile();
            File copy = new File(folder, new File(name).getName());
            Files.copy(contents, copy.toPath(), StandardCopyOption.REPLACE_EXISTING);
            return copy.getPath();
        } catch (Exception e) {
            return null;
        }
    }

    private final class Client extends WebViewClient {
        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            return !HOST.equals(request.getUrl().getHost());
        }

        @Override
        public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
            Uri address = request.getUrl();
            if (!HOST.equals(address.getHost())) return null;
            String[] headers = new String[2];
            // Everything that Rust shows belongs to the main thread, and this is another one.
            FutureTask<byte[]> answer = new FutureTask<>(() ->
                Eskop.respond(address.getPath(), address.getEncodedQuery(), headers));
            runOnUiThread(answer);
            byte[] contents = null;
            try {
                contents = answer.get(30, TimeUnit.SECONDS);
            } catch (Exception e) {
                // answered as not found
            }
            if (contents == null) {
                return new WebResourceResponse(null, null, 404, "Not Found", null, null);
            }
            String[] type = headers[0].split("; charset=");
            Map<String, String> rules = Map.of(
                "Content-Security-Policy", headers[1],
                "X-Content-Type-Options", "nosniff",
                "Referrer-Policy", "no-referrer",
                "Cache-Control", "no-store");
            return new WebResourceResponse(type[0], type.length > 1 ? type[1] : null,
                200, "OK", rules, new ByteArrayInputStream(contents));
        }
    }
}
