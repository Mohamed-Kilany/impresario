package com.impresario.stub

import android.annotation.SuppressLint
import android.graphics.Color
import android.os.Bundle
import android.view.ViewGroup
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.LinearLayout
import android.widget.TextView

/**
 * Native WebView fixture for INS-R7. The page is loaded from an in-memory
 * `data:`-like base URL so the stub still declares no network permission. The
 * home button, counter, input, and echo use stable ids/test ids the inspector
 * can target once `WebView.setWebContentsDebuggingEnabled(true)` exposes the
 * DevTools socket.
 */
class WebViewActivity : ScenarioActivity() {
    override fun scenarioTitle(): String = "WebView"

    override fun onCreate(savedInstanceState: Bundle?) {
        try {
            WebView.setWebContentsDebuggingEnabled(true)
        } catch (ignored: Throwable) {
            // A TV image without a WebView provider renders the fallback below.
        }
        super.onCreate(savedInstanceState)
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun buildScenario(column: LinearLayout) {
        val html = """
            <!doctype html>
            <html><head><meta charset="utf-8">
            <meta name="viewport" content="width=device-width, initial-scale=1">
            <title>Impresario WebView</title>
            <style>
              body { font-family: sans-serif; margin: 16px; }
              button, input { font-size: 18px; padding: 8px 12px; margin: 6px 0; }
              #webview-count, #webview-echo { font-size: 18px; }
            </style></head>
            <body>
              <h1 id="webview-heading" data-testid="webview-heading">WebView scenario</h1>
              <button id="webview-button" data-testid="webview-button" type="button" onclick="window.webviewTaps = (window.webviewTaps || 0) + 1; document.getElementById('webview-count').textContent = 'webview-taps=' + window.webviewTaps;">Tap WebView</button>
              <div id="webview-count" data-testid="webview-count">webview-taps=0</div>
              <input id="webview-input" data-testid="webview-input" type="text" placeholder="Type in WebView" oninput="document.getElementById('webview-echo').textContent = 'webview-echo:' + this.value;">
              <div id="webview-echo" data-testid="webview-echo">webview-echo:</div>
            </body></html>
        """.trimIndent()
        val webView = try {
            WebView(this).apply {
                id = R.id.stub_webview
                contentDescription = "webview content"
                setBackgroundColor(Color.WHITE)
                isFocusable = true
                isFocusableInTouchMode = true
                settings.javaScriptEnabled = true
                settings.domStorageEnabled = false
                webViewClient = WebViewClient()
                layoutParams = LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    0,
                    1f,
                ).apply { topMargin = dp(12) }
                loadDataWithBaseURL(
                    "https://stub.impresario.local/",
                    html,
                    "text/html",
                    "utf-8",
                    null,
                )
            }
        } catch (error: Throwable) {
            null
        }
        if (webView != null) {
            column.addView(webView)
        } else {
            column.addView(
                TextView(this).apply {
                    id = R.id.stub_webview_missing
                    text = "WebView provider unavailable"
                    textSize = 16f
                },
            )
        }
    }
}
