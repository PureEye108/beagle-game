package art.pureeye.beaglegame;

import android.app.Activity;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.WindowManager;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import java.io.InputStream;
import java.util.HashMap;
import java.util.Map;

/** Shows the game from the app's own files (folder assets/games). It never uses the internet. */
public class Main extends Activity {
    static final String HOST = "games.pureeye.app";
    static final String HOME = "https://" + HOST + "/games/";
    WebView web;

    @Override
    public void onCreate(Bundle saved) {
        super.onCreate(saved);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        if (Build.VERSION.SDK_INT >= 28) {
            getWindow().getAttributes().layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        }
        web = new WebView(this);
        web.setBackgroundColor(Color.rgb(51, 33, 48));
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(false);
        s.setAllowFileAccess(false);
        s.setAllowContentAccess(false);
        s.setTextZoom(100);
        s.setUserAgentString(s.getUserAgentString() + " CartoonGamesApp/1.1");
        web.setOverScrollMode(View.OVER_SCROLL_NEVER);
        web.setWebChromeClient(new WebChromeClient());
        web.setWebViewClient(new WebViewClient() {
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest r) {
                if (!HOST.equals(r.getUrl().getHost())) {
                    return empty(403);
                }
                String p = r.getUrl().getPath();
                if (p == null || !p.startsWith("/games/") || p.contains("..")) {
                    return empty(404);
                }
                p = p.substring(1);
                if (p.endsWith("/")) {
                    p += "index.html";
                } else if (p.lastIndexOf('.') < p.lastIndexOf('/')) {
                    p += ".html";
                }
                try {
                    InputStream in = getAssets().open(p);
                    String ext = p.substring(p.lastIndexOf('.') + 1);
                    String mime = TYPES.containsKey(ext) ? TYPES.get(ext) : "application/octet-stream";
                    boolean text = mime.startsWith("text/") || mime.contains("javascript") || mime.contains("json");
                    return new WebResourceResponse(mime, text ? "utf-8" : null, in);
                } catch (Exception e) {
                    return empty(404);
                }
            }

            @Override
            public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest r) {
                // only the app's own pages open; every other address is ignored
                return !HOST.equals(r.getUrl().getHost());
            }
        });
        setContentView(web);
        if (saved == null) {
            web.loadUrl(HOME);
        } else {
            web.restoreState(saved);
        }
    }

    static final Map<String, String> TYPES = new HashMap<>();
    static {
        TYPES.put("html", "text/html");
        TYPES.put("css", "text/css");
        TYPES.put("js", "text/javascript");
        TYPES.put("json", "application/json");
        TYPES.put("wasm", "application/wasm");
        TYPES.put("webp", "image/webp");
        TYPES.put("png", "image/png");
        TYPES.put("jpg", "image/jpeg");
        TYPES.put("woff2", "font/woff2");
    }

    static WebResourceResponse empty(int code) {
        return new WebResourceResponse("text/plain", "utf-8", code, code == 404 ? "Not Found" : "Forbidden", new HashMap<String, String>(), new java.io.ByteArrayInputStream(new byte[0]));
    }

    void hideBars() {
        web.setSystemUiVisibility(View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }

    @Override
    public void onWindowFocusChanged(boolean has) {
        super.onWindowFocusChanged(has);
        if (has) {
            hideBars();
        }
    }

    @Override
    protected void onSaveInstanceState(Bundle out) {
        super.onSaveInstanceState(out);
        web.saveState(out);
    }

    @Override
    protected void onPause() {
        super.onPause();
        web.onPause();
    }

    @Override
    protected void onResume() {
        super.onResume();
        web.onResume();
        hideBars();
    }

    /** Back: from the game to the start page, from the start page out of the app. */
    @Override
    public void onBackPressed() {
        web.evaluateJavascript("document.body.classList.contains('playing')", new ValueCallback<String>() {
            @Override
            public void onReceiveValue(String v) {
                if ("true".equals(v)) {
                    web.loadUrl(HOME);
                } else {
                    finish();
                }
            }
        });
    }
}
