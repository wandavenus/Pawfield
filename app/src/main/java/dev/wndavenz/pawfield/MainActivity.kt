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
    private lateinit var settingsScrim: View
    private lateinit var petDialog: LinearLayout
    private lateinit var petDialogName: TextView
    private lateinit var petDialogStatus: TextView
    private lateinit var infoRoot: FrameLayout
    private lateinit var petInfoView: PetInfoView
    private lateinit var infoName: TextView
    private lateinit var infoDetail: TextView
    private var focusedPet: FieldView.PetInfo? = null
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
        // Opt-out Force Dark buat seluruh pohon view (gear, panel
        // pengaturan + lisensi, dialog): inversi mode malam sistem/MIUI ngubah
        // warna pastel jd gelap + outline sprite jd putih di
        // Mi 9T pemilik. Tema v29 + FieldView jg opt-out.
        if (android.os.Build.VERSION.SDK_INT >= 29) {
            root.isForceDarkAllowed = false
        }
        root.addView(field, FrameLayout.LayoutParams(-1, -1))

        // Scrim transparan full-layar di bawah panel pengaturan:
        // pencet di mana aja di luar panel -> panel nutup
        // (permintaan pemilik 2026-12-28). Sentuhannya dimakan
        // scrim, jd tap penutup itu ga sekalian jd trick /
        // keluar zoom / teken lama hewan di ladang. Gear +
        // dialog info pet ada di atas scrim, tetep bs dipencet.
        settingsScrim = View(this).apply {
            visibility = View.GONE
            contentDescription = "Tutup pengaturan"
            setOnClickListener { setSettingsPanelOpen(false) }
        }
        root.addView(settingsScrim, FrameLayout.LayoutParams(-1, -1))

        // Menu pengaturan: gear kecil pojok kanan atas, panel pastel
        // buat milih FPS sprite 30/45/60 + lisensi/kredit GPL.
        // Ladang bersih tanpa pill kredit (permintaan pemilik
        // 2026-12-28). Tanpa toast.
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
                setSettingsPanelOpen(
                    settingsPanel.visibility != View.VISIBLE
                )
            }
        }
        val gearLp = FrameLayout.LayoutParams(dp(38), dp(38), Gravity.TOP or Gravity.END)
        gearLp.setMargins(dp(10), dp(10), dp(10), 0)
        root.addView(gear, gearLp)

        // Kotak dialog ngambang info pet: muncul pas kamera
        // fokus ke hewan, di bawah layar. Dipencet -> screen
        // info pet. Pencet ladang di mana aja -> keluar zoom
        // (dialog ikut ilang lewat onFocusInfo).
        petDialog = buildPetDialog()
        val dialogLp = FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT,
            FrameLayout.LayoutParams.WRAP_CONTENT,
            Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL
        )
        dialogLp.setMargins(dp(16), 0, dp(16), dp(22))
        root.addView(petDialog, dialogLp)

        // Screen info pet nutupin semua (gear/dialog)
        // pas kebuka; tombol back-nya sendiri di dlm.
        infoRoot = buildInfoRoot()
        root.addView(infoRoot, FrameLayout.LayoutParams(-1, -1))

        field.onFocusInfo = { info -> onFocusInfo(info) }

        setContentView(root)
        hideSystemBars()
    }

    /**
     * Buka/tutup panel pengaturan + scrim penutupnya sekaligus,
     * biar state-nya ga pernah pisah. Scrim cm tampil pas panel
     * kebuka di ladang; screen info pet nutupin semua, panel
     * wajib ketutup pas masuk ke sana (openPetInfo).
     */
    private fun setSettingsPanelOpen(open: Boolean) {
        settingsPanel.visibility = if (open) View.VISIBLE else View.GONE
        val infoOpen = ::infoRoot.isInitialized &&
            infoRoot.visibility == View.VISIBLE
        settingsScrim.visibility =
            if (SettingsPanelVisibility.shouldShowScrim(open, infoOpen)) {
                View.VISIBLE
            } else {
                View.GONE
            }
    }

    private fun buildPetDialog(): LinearLayout {
        val dialog = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            visibility = View.GONE
            background = pill(Color.argb(238, 255, 251, 244), dp(22).toFloat())
            setPadding(dp(18), dp(12), dp(14), dp(12))
            elevation = dp(6).toFloat()
            setOnClickListener { openPetInfo() }
        }
        val texts = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        petDialogName = TextView(this).apply {
            textSize = 16f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.rgb(62, 92, 70))
        }
        petDialogStatus = TextView(this).apply {
            textSize = 12.5f
            setTextColor(Color.rgb(96, 122, 102))
            setPadding(0, dp(2), 0, 0)
        }
        texts.addView(petDialogName)
        texts.addView(petDialogStatus)
        dialog.addView(
            texts,
            LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
        )
        dialog.addView(TextView(this).apply {
            text = "Info pet ›"
            textSize = 13.5f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.WHITE)
            background = pill(Color.rgb(125, 190, 140))
            setPadding(dp(14), dp(8), dp(14), dp(8))
        })
        return dialog
    }

    private fun hidePetDialog() {
        petDialog.animate().cancel()
        petDialog.visibility = View.GONE
        petDialog.alpha = 1f
        petDialog.translationY = 0f
    }

    private fun showPetDialog() {
        if (petDialog.visibility == View.VISIBLE) return
        petDialog.visibility = View.VISIBLE
        petDialog.alpha = 0f
        petDialog.translationY = dp(18).toFloat()
        petDialog.animate().alpha(1f).translationY(0f).setDuration(240).start()
    }

    private fun onFocusInfo(info: FieldView.PetInfo?) {
        focusedPet = info
        if (info != null) {
            petDialogName.text = "${info.displayName} · ${info.species} ${info.coat}"
            petDialogStatus.text = info.status
        }
        // Dialog cm di ladang: pas screen info pet kebuka dia
        // wajib sembunyi (elevation-nya di atas infoRoot, jd
        // tanpa ini dia ngambang di atas screen info). Balik
        // muncul pas closePetInfo klo masi mode fokus.
        if (PetDialogVisibility.shouldShow(
                info != null, infoRoot.visibility == View.VISIBLE
            )
        ) {
            showPetDialog()
        } else {
            hidePetDialog()
        }
    }

    private fun buildInfoRoot(): FrameLayout {
        val root = FrameLayout(this).apply {
            visibility = View.GONE
            if (android.os.Build.VERSION.SDK_INT >= 29) {
                isForceDarkAllowed = false
            }
        }
        petInfoView = PetInfoView(this)
        petInfoView.fpsProvider = { field.spriteFps }
        root.addView(petInfoView, FrameLayout.LayoutParams(-1, -1))

        val back = TextView(this).apply {
            text = "‹ Kembali"
            textSize = 14f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.rgb(62, 92, 70))
            background = pill(Color.argb(220, 255, 251, 244))
            setPadding(dp(16), dp(9), dp(16), dp(9))
            elevation = dp(4).toFloat()
            contentDescription = "Kembali ke ladang"
            setOnClickListener { closePetInfo() }
        }
        val backLp = FrameLayout.LayoutParams(-2, -2, Gravity.TOP or Gravity.START)
        backLp.setMargins(dp(14), dp(14), dp(14), 0)
        root.addView(back, backLp)

        val panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            background = pill(Color.argb(238, 255, 251, 244), dp(24).toFloat())
            setPadding(dp(20), dp(14), dp(20), dp(16))
            elevation = dp(6).toFloat()
        }
        infoName = TextView(this).apply {
            textSize = 21f
            gravity = Gravity.CENTER
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.rgb(62, 92, 70))
        }
        infoDetail = TextView(this).apply {
            textSize = 13.5f
            gravity = Gravity.CENTER
            setTextColor(Color.rgb(96, 122, 102))
            setPadding(0, dp(3), 0, 0)
        }
        panel.addView(infoName)
        panel.addView(infoDetail)
        panel.addView(TextView(this).apply {
            text = "Geser buat muter · ketuk buat emote"
            textSize = 12f
            gravity = Gravity.CENTER
            setTextColor(Color.rgb(125, 155, 132))
            setPadding(0, dp(9), 0, 0)
        })
        val panelLp = FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT,
            FrameLayout.LayoutParams.WRAP_CONTENT,
            Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL
        )
        panelLp.setMargins(dp(16), 0, dp(16), dp(22))
        root.addView(panel, panelLp)
        return root
    }

    private fun openPetInfo() {
        val pet = focusedPet ?: return
        if (infoRoot.visibility == View.VISIBLE) return
        infoName.text = pet.displayName
        infoDetail.text = "${pet.species} · coat ${pet.coat} · ${pet.status}"
        petInfoView.show(pet)
        // Dialog ladang sembunyi selama screen info kebuka.
        hidePetDialog()
        // Panel pengaturan jg ketutup: dialog bs dipencet pas
        // panel lg kebuka (dialog di atas scrim), dan panel
        // ga boleh nongol lg pas balik dr screen info.
        setSettingsPanelOpen(false)
        infoRoot.visibility = View.VISIBLE
        infoRoot.alpha = 0f
        infoRoot.animate().alpha(1f).setDuration(220).start()
        // Ladang pause render di belakang screen info.
        field.pause()
        petInfoView.start()
    }

    private fun closePetInfo() {
        if (infoRoot.visibility != View.VISIBLE) return
        petInfoView.stop()
        infoRoot.animate().cancel()
        infoRoot.visibility = View.GONE
        infoRoot.alpha = 1f
        field.resume()
        // Balik ke ladang: dialog muncul lg klo masi mode fokus
        // zoom. Status live nyusul lewat onFocusInfo frame
        // berikutnya klo berubah.
        if (PetDialogVisibility.shouldShow(focusedPet != null, false)) {
            showPetDialog()
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        when {
            infoRoot.visibility == View.VISIBLE -> closePetInfo()
            // Back pas panel pengaturan kebuka: nutup panel dl,
            // bkn keluar zoom / keluar app.
            settingsPanel.visibility == View.VISIBLE ->
                setSettingsPanelOpen(false)
            field.hasPetFocus -> field.clearPetFocus()
            else -> super.onBackPressed()
        }
    }

    private fun buildSettingsPanel(
        prefs: android.content.SharedPreferences
    ): LinearLayout {
        val panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            visibility = View.GONE
            // Sentuhan di dlm panel (termasuk area kosongnya)
            // dimakan panel, ga jatuh ke scrim di bawahnya,
            // jd ga ikut nutup. Tombol FPS + entri lisensi
            // tetep jalan normal.
            isClickable = true
            background = pill(Color.argb(235, 255, 251, 244), dp(18).toFloat())
            setPadding(dp(16), dp(12), dp(16), dp(14))
            // Panel + entri lisensi ikut opt-out Force Dark.
            if (android.os.Build.VERSION.SDK_INT >= 29) {
                isForceDarkAllowed = false
            }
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
        // Lisensi/kredit GPL: atribusi Pitterpat pindah dr pill
        // pojok ladang ke sini (permintaan pemilik 2026-12-28).
        // Ketuk entri ini buat teks lisensi penuh, sama kek
        // pill kredit sebelumnya. Atribusi ga boleh ilang.
        panel.addView(TextView(this).apply {
            text = "Lisensi"
            textSize = 12.5f
            setTextColor(Color.rgb(96, 122, 102))
            setPadding(0, dp(14), 0, dp(6))
        })
        panel.addView(TextView(this).apply {
            text = "Hewan dirender mesin asli Pitterpat oleh " +
                "RephlexZero · GNU GPL v3\nKetuk buat liat lisensi penuh ›"
            textSize = 12.5f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.rgb(62, 92, 70))
            background = pill(Color.argb(160, 226, 240, 222), dp(14).toFloat())
            setPadding(dp(12), dp(10), dp(12), dp(10))
            maxWidth = dp(250)
            contentDescription = "Lisensi Pitterpat GNU GPL v3"
            setOnClickListener { showLicense() }
        })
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
        if (infoRoot.visibility == View.VISIBLE) petInfoView.start()
        else field.resume()
    }

    override fun onPause() {
        petInfoView.stop()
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
