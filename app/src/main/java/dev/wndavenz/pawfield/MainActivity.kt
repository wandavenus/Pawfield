package dev.wndavenz.pawfield

import android.app.Activity
import android.app.AlertDialog
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.widget.FrameLayout
import android.widget.TextView

class MainActivity : Activity() {
    private lateinit var field: FieldView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        field = FieldView(this)
        val root = FrameLayout(this)
        root.addView(field, FrameLayout.LayoutParams(-1, -1))

        // Atribusi GPL: kecil melayang di pojok, ketuk buat lisensi penuh.
        val credits = TextView(this).apply {
            text = "Hewan dirender mesin asli Pitterpat oleh RephlexZero · GNU GPL v3"
            textSize = 10.5f
            setTextColor(Color.argb(210, 70, 98, 78))
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            background = GradientDrawable().apply {
                cornerRadius = 999f
                setColor(Color.argb(87, 255, 251, 244))
            }
            val padH = (9 * resources.displayMetrics.density).toInt()
            val padV = (3 * resources.displayMetrics.density).toInt()
            setPadding(padH, padV, padH, padV)
            setOnClickListener { showLicense() }
        }
        val lp = FrameLayout.LayoutParams(-2, -2, Gravity.BOTTOM or Gravity.START)
        val margin = (10 * resources.displayMetrics.density).toInt()
        lp.setMargins(margin, 0, margin, margin)
        root.addView(credits, lp)
        setContentView(root)
        hideSystemBars()
    }

    private fun hideSystemBars() {
        window.insetsController?.let { c ->
            c.hide(WindowInsets.Type.systemBars())
            c.systemBarsBehavior =
                WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) hideSystemBars()
    }

    override fun onResume() {
        super.onResume()
        field.resume()
    }

    override fun onPause() {
        field.pause()
        super.onPause()
    }

    private fun showLicense() {
        val text = runCatching {
            assets.open("pitterpat-LICENSE.txt").bufferedReader().readText()
        }.getOrDefault("Lisensi tidak ditemukan.")
        AlertDialog.Builder(this)
            .setTitle("Pitterpat · GNU GPL v3")
            .setMessage(text)
            .setPositiveButton("Tutup", null)
            .show()
    }
}
