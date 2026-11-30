package com.contraption8or.commandcenter;

import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.Window;
import android.webkit.JavascriptInterface;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.Inet4Address;
import java.net.InetAddress;
import java.net.NetworkInterface;
import java.net.URL;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;

/**
 * Command Center on Android: shows the phone version served by Command Center on the PC,
 * full-screen. The first screen finds the PC on the Wi-Fi (or takes an address, such as a
 * Tailscale one); after that the app opens straight onto it.
 */
public class MainActivity extends Activity {
    static final int PORT = 47821;
    static final String SETUP = "file:///android_asset/setup.html";
    static final String OFFLINE = "file:///android_asset/offline.html";

    private WebView web;
    private SharedPreferences prefs;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        prefs = getSharedPreferences("cc", MODE_PRIVATE);
        setColors("#0e1014", false);

        web = new WebView(this);
        web.setBackgroundColor(Color.parseColor("#0e1014"));
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setSupportZoom(false);
        s.setAllowFileAccess(true);
        s.setMediaPlaybackRequiresUserGesture(true);
        web.addJavascriptInterface(new Bridge(), "CCApp");
        web.setWebChromeClient(new WebChromeClient());
        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                Uri url = request.getUrl();
                String host = prefs.getString("host", "");
                boolean ours = "file".equals(url.getScheme())
                        || (url.getHost() != null && host.startsWith(url.getHost() + ":"));
                if (ours) return false;
                // Anything else (GitHub, links in notes) opens in the browser.
                try { startActivity(new Intent(Intent.ACTION_VIEW, url)); } catch (Exception ignored) { }
                return true;
            }

            @Override
            public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                if (request.isForMainFrame() && !"file".equals(request.getUrl().getScheme())) {
                    view.loadUrl(OFFLINE);
                }
            }
        });
        setContentView(web);

        if (state != null) {
            web.restoreState(state);
        } else {
            openSaved();
        }
    }

    @Override
    protected void onSaveInstanceState(Bundle out) {
        super.onSaveInstanceState(out);
        web.saveState(out);
    }

    private void openSaved() {
        String host = prefs.getString("host", null);
        web.loadUrl(host == null ? SETUP : "http://" + host + "/");
    }

    @Override
    public void onBackPressed() {
        if (web.canGoBack() && !OFFLINE.equals(web.getUrl())) {
            web.goBack();
        } else {
            super.onBackPressed();
        }
    }

    private void setColors(String bg, boolean light) {
        int color;
        try { color = Color.parseColor(bg); } catch (Exception e) { return; }
        Window w = getWindow();
        w.setStatusBarColor(color);
        w.setNavigationBarColor(color);
        if (Build.VERSION.SDK_INT >= 23) {
            int flags = w.getDecorView().getSystemUiVisibility();
            int lightBars = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
                    | (Build.VERSION.SDK_INT >= 26 ? View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR : 0);
            w.getDecorView().setSystemUiVisibility(light ? flags | lightBars : flags & ~lightBars);
        }
    }

    /** "192.168.1.20" → "192.168.1.20:47821"; keeps an explicit port. */
    static String normalize(String input) {
        String h = input.trim().replaceFirst("^https?://", "");
        int slash = h.indexOf('/');
        if (slash >= 0) h = h.substring(0, slash);
        if (h.isEmpty()) return null;
        return h.contains(":") ? h : h + ":" + PORT;
    }

    private void js(String code) {
        runOnUiThread(() -> web.evaluateJavascript(code, null));
    }

    /** What the pages in this app (and the phone version itself) can ask of Android. */
    class Bridge {
        @JavascriptInterface
        public String host() {
            return prefs.getString("host", "");
        }

        @JavascriptInterface
        public void connect(String input) {
            String h = normalize(input);
            if (h == null) return;
            prefs.edit().putString("host", h).apply();
            runOnUiThread(() -> {
                web.clearHistory();
                web.loadUrl("http://" + h + "/");
            });
        }

        @JavascriptInterface
        public void retry() {
            runOnUiThread(MainActivity.this::openSaved);
        }

        @JavascriptInterface
        public void changePc() {
            runOnUiThread(() -> web.loadUrl(SETUP));
        }

        @JavascriptInterface
        public void setColors(String bg, boolean light) {
            runOnUiThread(() -> MainActivity.this.setColors(bg, light));
        }

        /** Look for Command Center on every address of this phone's local network(s). */
        @JavascriptInterface
        public void scan() {
            new Thread(() -> {
                List<String> bases = new ArrayList<>();
                try {
                    for (NetworkInterface ni : Collections.list(NetworkInterface.getNetworkInterfaces())) {
                        if (!ni.isUp() || ni.isLoopback()) continue;
                        for (InetAddress a : Collections.list(ni.getInetAddresses())) {
                            if (a instanceof Inet4Address && a.isSiteLocalAddress()) {
                                String ip = a.getHostAddress();
                                String base = ip.substring(0, ip.lastIndexOf('.') + 1);
                                if (!bases.contains(base)) bases.add(base);
                            }
                        }
                    }
                } catch (Exception ignored) { }
                ExecutorService pool = Executors.newFixedThreadPool(48);
                for (String base : bases) {
                    for (int i = 1; i < 255; i++) {
                        final String ip = base + i;
                        pool.execute(() -> probe(ip));
                    }
                }
                pool.shutdown();
                try { pool.awaitTermination(30, TimeUnit.SECONDS); } catch (InterruptedException ignored) { }
                js("window.scanDone && scanDone(" + bases.size() + ")");
            }).start();
        }

        private void probe(String ip) {
            HttpURLConnection c = null;
            try {
                c = (HttpURLConnection) new URL("http://" + ip + ":" + PORT + "/api/hello").openConnection();
                c.setConnectTimeout(700);
                c.setReadTimeout(1500);
                if (c.getResponseCode() != 200) return;
                StringBuilder sb = new StringBuilder();
                try (BufferedReader r = new BufferedReader(new InputStreamReader(c.getInputStream()))) {
                    String line;
                    while ((line = r.readLine()) != null) sb.append(line);
                }
                JSONObject o = new JSONObject(sb.toString());
                if (!"command-center".equals(o.optString("app"))) return;
                js("window.found && found(" + JSONObject.quote(ip) + "," + JSONObject.quote(o.optString("name")) + ")");
            } catch (Exception ignored) {
            } finally {
                if (c != null) c.disconnect();
            }
        }
    }
}
