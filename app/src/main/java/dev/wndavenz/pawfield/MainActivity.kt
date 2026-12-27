package dev.wndavenz.pawfield

import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView

class MainActivity : Activity() {
    private lateinit var field: FieldView
    private lateinit var settingsPanel: LinearLayout
    private val fpsButtons = mutableMapOf<Int, TextView>()

    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()

    private fun pill(color: Int, radius: Float = 999f) = GradientDrawable().apply {
        cornerRadius = radius
        setColor(color)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        field = FieldView(this)
        val prefs = getSharedPreferences(FpsSetting.PREFS_NAME, Context.MODE_PRIVATE)
        field.spriteFps = FpsSetting.validate(
            prefs.getInt(FpsSetting.PREF_KEY, FpsSetting.DEFAULT)
        )
        val root = FrameLayout(this)
        // Opt-out Force Dark buat seluruh pohon view (pill kredit,
        // gear, panel): inversi mode malam sistem/MIUI ngubah
        // warna pastel jd gelap + outline sprite jd putih di
        // Mi 9T pemilik. Tema v29 + FieldView jg opt-out.
        if (android.os.Build.VERSION.SDK_INT >= 29) {
            root.isForceDarkAllowed = false
        }
        root.addView(field, FrameLayout.LayoutParams(-1, -1))

        // Atribusi GPL: kecil melayang di pojok, ketuk buat lisensi penuh.
        val credits = TextView(this).apply {
            text = "Hewan dirender mesin asli Pitterpat oleh RephlexZero · GNU GPL v3"
            textSize = 10.5f
            setTextColor(Color.argb(210, 70, 98, 78))
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            background = pill(Color.argb(87, 255, 251, 244))
            setPadding(dp(9), dp(3), dp(9), dp(3))
            setOnClickListener { showLicense() }
        }
        val creditsLp = FrameLayout.LayoutParams(-2, -2, Gravity.BOTTOM or Gravity.START)
        creditsLp.setMargins(dp(10), 0, dp(10), dp(10))
        root.addView(credits, creditsLp)

        // Menu pengaturan: gear kecil pojok kanan atas, panel pastel
        // buat milih FPS sprite 30/45/60. Tanpa toast.
        settingsPanel = buildSettingsPanel(prefs)
        val panelLp = FrameLayout.LayoutParams(-2, -2, Gravity.TOP or Gravity.END)
        panelLp.setMargins(dp(10), dp(52), dp(10), 0)
        root.addView(settingsPanel, panelLp)

        val gear = TextView(this).apply {
            text = "⚙"
            textSize = 17f
            gravity = Gravity.CENTER
            setTextColor(Color.argb(220, 70, 98, 78))
            background = pill(Color.argb(110, 255, 251, 244))
            contentDescription = "Pengaturan"
            setOnClickListener {
                settingsPanel.visibility =
                    if (settingsPanel.visibility == View.VISIBLE) View.GONE
                    else View.VISIBLE
            }
        }
        val gearLp = FrameLayout.LayoutParams(dp(38), dp(38), Gravity.TOP or Gravity.END)
        gearLp.setMargins(dp(10), dp(10), dp(10), 0)
        root.addView(gear, gearLp)

        setContentView(root)
        hideSystemBars()
    }

    private fun buildSettingsPanel(
        prefs: android.content.SharedPreferences
    ): LinearLayout {
        val panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            visibility = View.GONE
            background = pill(Color.argb(235, 255, 251, 244), dp(18).toFloat())
            setPadding(dp(16), dp(12), dp(16), dp(14))
        }
        panel.addView(TextView(this).apply {
            text = "Pengaturan"
            textSize = 15f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.rgb(62, 92, 70))
        })
        panel.addView(TextView(this).apply {
            text = "FPS sprite"
            textSize = 12.5f
            setTextColor(Color.rgb(96, 122, 102))
            setPadding(0, dp(8), 0, dp(8))
        })
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
        }
        for (fps in FpsSetting.OPTIONS) {
            val button = TextView(this).apply {
                text = "$fps"
                textSize = 14f
                gravity = Gravity.CENTER
                typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
                setPadding(dp(18), dp(8), dp(18), dp(8))
                setOnClickListener {
                    // Langsung berlaku, kesimpen buat dibuka ulang.
                    field.spriteFps = fps
                    prefs.edit().putInt(FpsSetting.PREF_KEY, fps).apply()
                    refreshFpsButtons()
                }
            }
            fpsButtons[fps] = button
            val lp = LinearLayout.LayoutParams(-2, -2)
            if (fps != FpsSetting.OPTIONS.first()) lp.marginStart = dp(8)
            row.addView(button, lp)
        }
        panel.addView(row)
        refreshFpsButtons()
        return panel
    }

    private fun refreshFpsButtons() {
        for ((fps, button) in fpsButtons) {
            val selected = fps == field.spriteFps
            button.background = pill(
                if (selected) Color.rgb(125, 190, 140)
                else Color.argb(160, 226, 240, 222)
            )
            button.setTextColor(
                if (selected) Color.WHITE else Color.rgb(62, 92, 70)
            )
        }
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
