package dev.wndavenz.pawfield

import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.Gravity
import android.view.KeyEvent
import android.view.View
import android.window.OnBackInvokedCallback
import android.window.OnBackInvokedDispatcher
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.Switch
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
    private lateinit var fieldButton: TextView
    private lateinit var gearButton: TextView
    private var settingsPage: String? = null
    private var edgeToEdge = EdgeToEdgeSetting.DEFAULT
    private var fieldDialogOpen = false
    private var insetTop = 0
    private var insetBottom = 0
    private var insetLeft = 0
    private var insetRight = 0
    private var rootRef: FrameLayout? = null
    private var activeDialog: AlertDialog? = null
    private lateinit var prefsRef: android.content.SharedPreferences
    private val debugHandler = android.os.Handler(android.os.Looper.getMainLooper())
    private var debugStatusView: TextView? = null
    private val debugPoll = object : Runnable {
        override fun run() {
            debugStatusView?.let { v ->
                if (settingsPanel.visibility == View.VISIBLE && settingsPage == "debug") {
                    val st = field.eventStatus()
                    v.text = if (st.type != null)
                        "Lagi jalan: ${field.eventTypes.firstOrNull { it.first == st.type }?.second} · sisa ${st.remaining.toInt()} dtk"
                    else "Ga ada event jalan · event acak berikutnya ±${st.nextIn.toInt()} dtk"
                    debugHandler.postDelayed(this, 500)
                }
            }
        }
    }
    private lateinit var audio: AudioEngine
    private val envHandler = android.os.Handler(
        android.os.Looper.getMainLooper()
    )
    private val envPoll = object : Runnable {
        override fun run() {
            if (::audio.isInitialized) {
                audio.setEnvironment(field.audioWeights())
            }
            envHandler.postDelayed(this, 1000)
        }
    }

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
        audio = AudioEngine(this).apply {
            musicVolume = VolumeSetting.validate(
                prefs.getInt(
                    VolumeSetting.PREF_KEY_MUSIC,
                    VolumeSetting.DEFAULT_MUSIC
                )
            )
            sfxVolume = VolumeSetting.validate(
                prefs.getInt(
                    VolumeSetting.PREF_KEY_SFX, VolumeSetting.DEFAULT_SFX
                )
            )
        }
        field.onPetTap = { petId -> audio.playPet(petId) }
        prefsRef = prefs
        edgeToEdge = EdgeToEdgeSetting.resolve(
            if (prefs.contains(EdgeToEdgeSetting.PREF_KEY))
                prefs.getBoolean(EdgeToEdgeSetting.PREF_KEY,
                    EdgeToEdgeSetting.DEFAULT)
            else null)
        field.setField(FieldCatalog.validateField(
            prefs.getString("field_id", FieldCatalog.DEFAULT_FIELD)))
        field.setWeatherLock(WeatherLock.validate(
            prefs.getString("weather_lock", null)))
        if (prefs.contains("time_lock")) {
            field.setTimeLock(TimeLock.validateHour(
                prefs.getFloat("time_lock", 12f)))
        }
        field.setFx(FxSettings(
            cloudShadow = prefs.getBoolean("fx_cloudShadow", false),
            rim = prefs.getBoolean("fx_rim", false),
            grade = prefs.getBoolean("fx_grade", false),
            squash = prefs.getBoolean("fx_squash", false),
            footprints = prefs.getBoolean("fx_footprints", false),
            reflection = prefs.getBoolean("fx_reflection", false)
        ))
        val root = FrameLayout(this)
        rootRef = root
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
            importantForAccessibility =
                View.IMPORTANT_FOR_ACCESSIBILITY_NO
            setOnClickListener { setSettingsPanelOpen(false) }
        }
        root.addView(settingsScrim, FrameLayout.LayoutParams(-1, -1))

        // Menu pengaturan: gear kecil pojok kanan atas, panel pastel
        // buat milih FPS sprite 30/45/60 + lisensi/kredit GPL.
        // Ladang bersih tanpa pill kredit (permintaan pemilik
        // 2026-12-28). Tanpa toast.
        settingsPanel = buildSettingsPanel()
        val panelLp = FrameLayout.LayoutParams(-2, -2, Gravity.TOP or Gravity.END)
        panelLp.setMargins(dp(10), dp(10), dp(10), dp(10))
        root.addView(settingsPanel, panelLp)

        gearButton = TextView(this).apply {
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
        val gearLp = FrameLayout.LayoutParams(dp(48), dp(48), Gravity.TOP or Gravity.END)
        gearLp.setMargins(dp(10), dp(10), dp(10), 0)
        root.addView(gearButton, gearLp)

        // Tombol Field Tambahan tetep misah di bawah settings
        // (perintah pemilik), ikon bunga, dialog preview field.
        fieldButton = TextView(this).apply {
            text = "❀"
            textSize = 17f
            gravity = Gravity.CENTER
            setTextColor(Color.argb(220, 190, 110, 150))
            background = pill(Color.argb(110, 255, 251, 244))
            contentDescription = "Field Tambahan"
            setOnClickListener { showFieldDialog() }
        }
        val fieldLp = FrameLayout.LayoutParams(dp(48), dp(48), Gravity.TOP or Gravity.END)
        fieldLp.setMargins(dp(10), dp(64), dp(10), 0)
        root.addView(fieldButton, fieldLp)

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
        setupTransparentBars(root)
        registerBackCallback()
    }

    /**
     * Buka/tutup panel pengaturan + scrim penutupnya sekaligus,
     * biar state-nya ga pernah pisah. Scrim cm tampil pas panel
     * kebuka di ladang; screen info pet nutupin semua, panel
     * wajib ketutup pas masuk ke sana (openPetInfo).
     */
    private fun setSettingsPanelOpen(open: Boolean, sound: Boolean = true) {
        val wasOpen = settingsPanel.visibility == View.VISIBLE
        if (open && !wasOpen) showSettingsPage(null)
        settingsPanel.visibility = if (open) View.VISIBLE else View.GONE
        if (sound && ::audio.isInitialized && open != wasOpen) {
            audio.playSfx(
                if (open) AudioAssets.UI_PANEL_OPEN
                else AudioAssets.UI_PANEL_CLOSE
            )
        }
        val infoOpen = ::infoRoot.isInitialized &&
            infoRoot.visibility == View.VISIBLE
        settingsScrim.visibility =
            if (SettingsPanelVisibility.shouldShowScrim(open, infoOpen)) {
                View.VISIBLE
            } else {
                View.GONE
            }
        // Panel kebuka: tombol melayang + dialog info pet
        // sembunyi biar panel bersih (gear/bunga ga nongol di
        // atas panel, dialog bawah ga tabrakan panel 74%
        // tinggi layar). Panel nutup: balik muncul klo masi
        // fokus di ladang.
        updateFloatingButtons()
        updatePetDialogVisibility()
    }

    /**
     * Gear + tombol Field Tambahan cm tampil di ladang bersih:
     * sembunyi pas panel pengaturan / dialog Field Tambahan /
     * screen info pet kebuka, balik muncul pas ketutup.
     * Tap-luar (scrim) + back tetep nutup panel spt biasa.
     */
    private fun updateFloatingButtons() {
        if (!::gearButton.isInitialized) return
        val show = FloatingButtonsVisibility.shouldShow(
            settingsPanelOpen =
                ::settingsPanel.isInitialized &&
                    settingsPanel.visibility == View.VISIBLE,
            fieldDialogOpen = fieldDialogOpen,
            infoScreenOpen =
                ::infoRoot.isInitialized &&
                    infoRoot.visibility == View.VISIBLE
        )
        val vis = if (show) View.VISIBLE else View.GONE
        gearButton.visibility = vis
        fieldButton.visibility = vis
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

    /**
     * Satu pintu visibilitas dialog melayang: tampil cm klo
     * fokus && panel pengaturan nutup && screen info nutup.
     * Semua jalur (fokus berubah, panel buka/tutup, masuk/
     * keluar screen info) lewat sini biar state-nya ga drift.
     * Bug 1.15: openPetInfo nyembunyiin dialog trus
     * setSettingsPanelOpen(false) ngitung infoOpen sblm
     * infoRoot visible, dialog dihidupin lg nimpa panel nama
     * screen info.
     */
    private fun updatePetDialogVisibility() {
        if (!::petDialog.isInitialized) return
        val show = PetDialogVisibility.shouldShow(
            hasFocus = focusedPet != null,
            infoScreenOpen = ::infoRoot.isInitialized &&
                infoRoot.visibility == View.VISIBLE,
            settingsPanelOpen = ::settingsPanel.isInitialized &&
                settingsPanel.visibility == View.VISIBLE
        )
        if (show) showPetDialog() else hidePetDialog()
    }

    private fun showPetDialog() {
        if (petDialog.visibility == View.VISIBLE) return
        petDialog.visibility = View.VISIBLE
        petDialog.alpha = 0f
        petDialog.translationY = dp(18).toFloat()
        petDialog.animate().alpha(1f).translationY(0f).setDuration(240).start()
    }

    private fun onFocusInfo(info: FieldView.PetInfo?) {
        val wasFocused = focusedPet != null
        focusedPet = info
        if (::audio.isInitialized && infoRoot.visibility != View.VISIBLE) {
            if (info != null && !wasFocused) {
                audio.playSfx(AudioAssets.UI_ZOOM_IN)
                audio.playSfx(AudioAssets.UI_DIALOG_OPEN, 0.7f)
            } else if (info == null && wasFocused) {
                audio.playSfx(AudioAssets.UI_DIALOG_CLOSE)
            }
        }
        if (info != null) {
            petDialogName.text = "${info.displayName} · ${info.species} ${info.coat}"
            petDialogStatus.text = info.status
        }
        // Dialog cm di ladang bersih: sembunyi pas screen
        // info / panel pengaturan kebuka.
        updatePetDialogVisibility()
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
        petInfoView.onEmote = { audio.playSfx(AudioAssets.EMOTE) }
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
            contentDescription = "Panel info pet"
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
        // infoRoot visible DL: nutup panel di bawah ngitung
        // visibilitas dialog dr state ini, klo urutannya
        // kebalik dialog melayang dihidupin lg nimpa panel
        // nama screen info (bug 1.15).
        infoRoot.visibility = View.VISIBLE
        // Panel pengaturan ketutup + dialog ladang sembunyi
        // selama screen info kebuka; panel ga boleh nongol
        // lg pas balik dr screen info.
        setSettingsPanelOpen(false, sound = false)
        updatePetDialogVisibility()
        audio.playSfx(AudioAssets.UI_CONFIRM)
        updateFloatingButtons()
        infoRoot.alpha = 0f
        infoRoot.animate().alpha(1f).setDuration(220).start()
        // Ladang pause render di belakang screen info.
        field.pause()
        petInfoView.start()
    }

    private fun closePetInfo() {
        if (infoRoot.visibility != View.VISIBLE) return
        audio.playSfx(AudioAssets.UI_DIALOG_CLOSE)
        petInfoView.stop()
        infoRoot.animate().cancel()
        infoRoot.visibility = View.GONE
        updateFloatingButtons()
        infoRoot.alpha = 1f
        field.resume()
        // Balik ke ladang: dialog muncul lg klo masi mode fokus
        // zoom. Status live nyusul lewat onFocusInfo frame
        // berikutnya klo berubah.
        updatePetDialogVisibility()
    }

    /**
     * Back tanpa onBackPressed deprecated: API 33+ lewat
     * OnBackInvokedDispatcher (jalur predictive back modern),
     * di bawah itu tombol back fisik ditangkep di
     * dispatchKeyEvent. Dialog AlertDialog (Field Tambahan,
     * lisensi) jendela terpisah, back-nya ditangani dialog
     * sendiri duluan di kedua jalur. Urutan aksinya persis
     * perilaku lama, dipin di BackNavigation + unit test.
     */
    private fun registerBackCallback() {
        if (android.os.Build.VERSION.SDK_INT >= 33) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                OnBackInvokedCallback { handleBack() }
            )
        }
    }

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        if (android.os.Build.VERSION.SDK_INT < 33 &&
            event.keyCode == KeyEvent.KEYCODE_BACK
        ) {
            // DOWN dimakan biar ga bunyi/beep, aksi di UP
            // spt onBackPressed lama.
            if (event.action == KeyEvent.ACTION_UP &&
                !event.isCanceled
            ) {
                handleBack()
            }
            return true
        }
        return super.dispatchKeyEvent(event)
    }

    private fun handleBack() {
        when (BackNavigation.decide(
            infoScreenOpen = infoRoot.visibility == View.VISIBLE,
            settingsPanelOpen =
                settingsPanel.visibility == View.VISIBLE,
            settingsSubpageOpen = settingsPage != null,
            hasPetFocus = field.hasPetFocus
        )) {
            BackNavigation.Action.CLOSE_INFO -> closePetInfo()
            // Back pas panel pengaturan kebuka: nutup panel dl,
            // bkn keluar zoom / keluar app.
            BackNavigation.Action.SETTINGS_PAGE_BACK ->
                showSettingsPage(null)
            BackNavigation.Action.CLOSE_SETTINGS ->
                setSettingsPanelOpen(false)
            BackNavigation.Action.CLEAR_FOCUS ->
                field.clearPetFocus()
            BackNavigation.Action.EXIT -> finish()
        }
    }

    /**
     * Panel pengaturan berjudul (perintah pemilik): daftar
     * judul dgn ringkasan status, tap judul seluruh konten
     * ganti jd pengaturan itu + tombol kembali. Field
     * Tambahan tetep tombol misah di luar panel.
     */
    private fun buildSettingsPanel(): LinearLayout {
        val panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            visibility = View.GONE
            isClickable = true
            background = pill(Color.argb(242, 255, 251, 244), dp(18).toFloat())
            setPadding(dp(16), dp(12), dp(16), dp(14))
            if (android.os.Build.VERSION.SDK_INT >= 29) {
                isForceDarkAllowed = false
            }
        }
        settingsPanelRef = panel
        showSettingsPage(null)
        return panel
    }

    private lateinit var settingsPanelRef: LinearLayout

    private fun panelTitle(text: String) = TextView(this).apply {
        this.text = text
        textSize = 15f
        typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
        setTextColor(Color.rgb(62, 92, 70))
    }

    private fun panelLabel(text: String, topPad: Int = 8) = TextView(this).apply {
        this.text = text
        textSize = 12.5f
        setTextColor(Color.rgb(96, 122, 102))
        setPadding(0, dp(topPad), 0, dp(6))
    }

    private fun chipRow(options: List<Pair<String, Boolean>>,
                        onPick: (Int) -> Unit): LinearLayout {
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        options.forEachIndexed { i, (label, selected) ->
            val chip = TextView(this).apply {
                text = label
                textSize = 13f
                gravity = Gravity.CENTER
                typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
                setPadding(dp(12), dp(8), dp(12), dp(8))
                background = pill(if (selected) Color.rgb(125, 190, 140)
                    else Color.argb(160, 226, 240, 222))
                setTextColor(if (selected) Color.rgb(30, 58, 38)
                    else Color.rgb(62, 92, 70))
                if (android.os.Build.VERSION.SDK_INT >= 30) {
                    stateDescription = if (selected) "terpilih" else null
                }
                setOnClickListener { audio.playSfx(AudioAssets.UI_CLICK); onPick(i) }
            }
            val lp = LinearLayout.LayoutParams(-2, -2)
            if (i > 0) lp.marginStart = dp(8)
            row.addView(chip, lp)
        }
        return row
    }

    private fun showSettingsPage(page: String?, preserveScroll: Boolean = false) {
        val prevScrollY = if (preserveScroll) {
            (settingsPanelRef.getChildAt(0) as? ScrollView)?.scrollY ?: 0
        } else 0
        settingsPage = page
        val panel = settingsPanelRef
        panel.removeAllViews()
        debugStatusView = null
        val scroll = ScrollView(this).apply { isFillViewport = false }
        val content = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        scroll.addView(content)
        // Ukuran dr window skrng (bkn display penuh): rotasi /
        // split-screen ga bikin panel kepotong (audit 1.16).
        val winW = rootRef?.width?.takeIf { it > 0 }
            ?: resources.displayMetrics.widthPixels
        val winH = rootRef?.height?.takeIf { it > 0 }
            ?: resources.displayMetrics.heightPixels
        val panelW = minOf(dp(292), winW - dp(52)).coerceAtLeast(dp(200))
        val maxPanelH = (winH * 0.74f).toInt()
        panel.addView(scroll, LinearLayout.LayoutParams(panelW, maxPanelH))
        if (prevScrollY > 0) scroll.post { scroll.scrollTo(0, prevScrollY) }
        if (page == null) {
            content.addView(panelTitle("Pengaturan"))
            val titles = listOf(
                Triple("umum", "Umum",
                    "FPS ${field.spriteFps} · musik ${audio.musicVolume}% · sfx ${audio.sfxVolume}% · edge-to-edge ${if (edgeToEdge) "nyala" else "mati"}"),
                Triple("efek", "Efek dan Grafis",
                    "${field.fx.onCount} dari ${FxSettings.DEFS.size} nyala"),
                Triple("cuaca", "Cuaca", field.weatherSummary()),
                Triple("waktu", "Waktu", field.timeSummary()),
                Triple("debug", "Debug Event",
                    field.eventStatus().type?.let {
                        "Lagi jalan: ${field.eventTypes.firstOrNull { e -> e.first == it }?.second}"
                    } ?: "Ga ada event jalan")
            )
            for ((id, title, summary) in titles) {
                val row = LinearLayout(this).apply {
                    orientation = LinearLayout.VERTICAL
                    background = pill(Color.argb(150, 226, 240, 222), dp(14).toFloat())
                    setPadding(dp(14), dp(10), dp(14), dp(10))
                    contentDescription = title
                    setOnClickListener {
                        audio.playSfx(AudioAssets.UI_CLICK)
                        showSettingsPage(id)
                    }
                }
                row.addView(TextView(this).apply {
                    text = "$title  ›"
                    textSize = 14.5f
                    typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
                    setTextColor(Color.rgb(62, 92, 70))
                })
                row.addView(TextView(this).apply {
                    text = summary
                    textSize = 12f
                    setTextColor(Color.rgb(96, 122, 102))
                })
                val lp = LinearLayout.LayoutParams(-1, -2)
                lp.topMargin = dp(8)
                content.addView(row, lp)
            }
            return
        }
        // Halaman judul: kembali + kontennya doang.
        content.addView(TextView(this).apply {
            text = "‹ Pengaturan"
            textSize = 13.5f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.rgb(96, 122, 102))
            setPadding(0, dp(12), 0, dp(12))
            minHeight = dp(48)
            setOnClickListener {
                audio.playSfx(AudioAssets.UI_CLICK)
                showSettingsPage(null)
            }
        })
        when (page) {
            "umum" -> buildUmumPage(content)
            "efek" -> buildEfekPage(content)
            "cuaca" -> buildCuacaPage(content)
            "waktu" -> buildWaktuPage(content)
            "debug" -> buildDebugPage(content)
        }
    }

    private fun buildUmumPage(content: LinearLayout) {
        val prefs = prefsRef
        content.addView(panelTitle("Umum"))
        content.addView(panelLabel("FPS sprite"))
        content.addView(chipRow(FpsSetting.OPTIONS.map {
            "$it" to (it == field.spriteFps)
        }) { i ->
            val fps = FpsSetting.OPTIONS[i]
            field.spriteFps = fps
            prefs.edit().putInt(FpsSetting.PREF_KEY, fps).apply()
            showSettingsPage("umum", preserveScroll = true)
        })
        content.addView(volumeSliderRow(
            label = "Volume musik", initial = audio.musicVolume,
            onChange = { value ->
                audio.musicVolume = value
                audio.onVolumesChanged()
            },
            onPersist = { value ->
                prefs.edit().putInt(VolumeSetting.PREF_KEY_MUSIC, value).apply()
            }
        ))
        content.addView(volumeSliderRow(
            label = "Volume sfx", initial = audio.sfxVolume,
            onChange = { value ->
                audio.sfxVolume = value
                audio.onVolumesChanged()
            },
            onPersist = { value ->
                prefs.edit().putInt(VolumeSetting.PREF_KEY_SFX, value).apply()
            },
            onRelease = { audio.playSfx(AudioAssets.UI_CLICK) }
        ))
        content.addView(panelLabel("Tampilan", 14))
        val edgeRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, dp(6), 0, dp(6))
        }
        val edgeTexts = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        edgeTexts.addView(TextView(this).apply {
            text = "Edge-to-edge"; textSize = 13.5f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.rgb(62, 92, 70))
        })
        edgeTexts.addView(TextView(this).apply {
            text = "Status bar + gesture bar transparan, field " +
                "sampe belakang bar. Mati: full screen, bar " +
                "sembunyi, swipe dr tepi buat munculin."
            textSize = 11.5f
            setTextColor(Color.rgb(96, 122, 102))
        })
        edgeRow.addView(edgeTexts, LinearLayout.LayoutParams(0, -2, 1f))
        edgeRow.addView(Switch(this).apply {
            isChecked = edgeToEdge
            contentDescription = "Edge-to-edge"
            setOnCheckedChangeListener { _, checked ->
                edgeToEdge = checked
                prefs.edit().putBoolean(
                    EdgeToEdgeSetting.PREF_KEY, checked).apply()
                audio.playSfx(AudioAssets.UI_CLICK)
                rootRef?.let { applyEdgeToEdge(it) }
            }
        })
        content.addView(edgeRow)
        content.addView(panelLabel("Lisensi", 14))
        content.addView(TextView(this).apply {
            text = "Hewan dirender mesin asli Pitterpat oleh " +
                "RephlexZero · GNU GPL v3\nMusik + sfx CC0, " +
                "kredit di lisensi penuh\nKetuk buat liat lisensi penuh ›"
            textSize = 12.5f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.rgb(62, 92, 70))
            background = pill(Color.argb(160, 226, 240, 222), dp(14).toFloat())
            setPadding(dp(12), dp(10), dp(12), dp(10))
            contentDescription = "Lisensi Pitterpat GNU GPL v3"
            setOnClickListener { showLicense() }
        })
    }

    private fun saveFx() {
        val f = field.fx
        prefsRef.edit()
            .putBoolean("fx_cloudShadow", f.cloudShadow)
            .putBoolean("fx_rim", f.rim)
            .putBoolean("fx_grade", f.grade)
            .putBoolean("fx_squash", f.squash)
            .putBoolean("fx_footprints", f.footprints)
            .putBoolean("fx_reflection", f.reflection)
            .apply()
    }

    private fun buildEfekPage(content: LinearLayout) {
        content.addView(panelTitle("Efek dan Grafis"))
        content.addView(panelLabel(
            "Semua mati secara default. Partikel ambient selalu " +
                "aktif otomatis nyesuain waktu, cuaca, musim, dan field."))
        for ((id, name, desc) in FxSettings.DEFS) {
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding(0, dp(6), 0, dp(6))
            }
            val texts = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
            }
            texts.addView(TextView(this).apply {
                text = name; textSize = 13.5f
                typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
                setTextColor(Color.rgb(62, 92, 70))
            })
            texts.addView(TextView(this).apply {
                text = desc; textSize = 11.5f
                setTextColor(Color.rgb(96, 122, 102))
            })
            row.addView(texts, LinearLayout.LayoutParams(0, -2, 1f))
            row.addView(Switch(this).apply {
                isChecked = field.fx.get(id)
                contentDescription = name
                setOnCheckedChangeListener { _, on ->
                    field.setFx(field.fx.with(id, on)); saveFx()
                }
            })
            content.addView(row)
        }
        content.addView(chipRow(listOf(
            "Semua nyala" to (field.fx.onCount == FxSettings.DEFS.size),
            "Semua mati" to (field.fx.onCount == 0)
        )) { i ->
            field.setFx(FxSettings.all(i == 0)); saveFx()
            showSettingsPage("efek", preserveScroll = true)
        })
    }

    private fun buildCuacaPage(content: LinearLayout) {
        content.addView(panelTitle("Cuaca"))
        content.addView(panelLabel(
            "Skrng: ${field.weatherSummary()}. Pilihan dikunci sampe Acak dipilih lg."))
        val opts = WeatherLock.OPTIONS
        // Dua baris chip biar muat panel.
        for (chunk in opts.chunked(4)) {
            val row = chipRow(chunk.map { (id, label) ->
                label to (field.weatherLock == id)
            }) { i ->
                field.setWeatherLock(chunk[i].first)
                prefsRef.edit().apply {
                    val id = chunk[i].first
                    if (id == null) remove("weather_lock")
                    else putString("weather_lock", id)
                }.apply()
                showSettingsPage("cuaca", preserveScroll = true)
            }
            val lp = LinearLayout.LayoutParams(-2, -2)
            lp.topMargin = dp(8)
            content.addView(row, lp)
        }
    }

    private fun buildWaktuPage(content: LinearLayout) {
        content.addView(panelTitle("Waktu"))
        content.addView(panelLabel("Skrng: ${field.timeSummary()}"))
        for (chunk in TimeLock.PRESETS.chunked(3)) {
            val row = chipRow(chunk.map { (label, hour) ->
                label to (field.timeLockHour != null &&
                    kotlin.math.abs(field.timeLockHour!! - hour) < 0.01f)
            }) { i ->
                field.setTimeLock(chunk[i].second)
                prefsRef.edit().putFloat("time_lock", chunk[i].second).apply()
                showSettingsPage("waktu", preserveScroll = true)
            }
            val lp = LinearLayout.LayoutParams(-2, -2)
            lp.topMargin = dp(8)
            content.addView(row, lp)
        }
        val hourLabel = panelLabel(
            "Jam: ${TimeLock.clockLabel(field.timeLockHour ?: field.currentHour())}", 14)
        content.addView(hourLabel)
        content.addView(SeekBar(this).apply {
            max = 24 * 4
            progress = ((field.timeLockHour ?: field.currentHour()) * 4).toInt()
            val green = Color.rgb(125, 190, 140)
            progressTintList = android.content.res.ColorStateList.valueOf(green)
            thumbTintList = android.content.res.ColorStateList.valueOf(green)
            contentDescription = "Slider jam"
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(bar: SeekBar?, v: Int, fromUser: Boolean) {
                    if (fromUser) {
                        field.setTimeLock(v / 4f)
                        prefsRef.edit().putFloat("time_lock", v / 4f).apply()
                        hourLabel.text = "Jam: ${TimeLock.clockLabel(v / 4f)} · " +
                            TimeLock.phaseLabel(v / 4f)
                    }
                }
                override fun onStartTrackingTouch(bar: SeekBar?) {}
                override fun onStopTrackingTouch(bar: SeekBar?) { showSettingsPage("waktu", preserveScroll = true) }
            })
        }, LinearLayout.LayoutParams(-1, -2))
        val autoRow = chipRow(listOf(
            "Jalan Otomatis" to (field.timeLockHour == null)
        )) {
            field.setTimeLock(null)
            prefsRef.edit().remove("time_lock").apply()
            showSettingsPage("waktu", preserveScroll = true)
        }
        val lp = LinearLayout.LayoutParams(-2, -2); lp.topMargin = dp(8)
        content.addView(autoRow, lp)
    }

    private fun buildDebugPage(content: LinearLayout) {
        content.addView(panelTitle("Debug Event"))
        val status = panelLabel("", 8)
        debugStatusView = status
        content.addView(status)
        debugHandler.removeCallbacks(debugPoll)
        debugHandler.post(debugPoll)
        for ((id, name) in field.eventTypes) {
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                background = pill(Color.argb(150, 226, 240, 222), dp(14).toFloat())
                setPadding(dp(14), dp(10), dp(14), dp(10))
                contentDescription = "Jalanin event $name"
                setOnClickListener {
                    audio.playSfx(AudioAssets.UI_CLICK)
                    field.debugForceEvent(id)
                    setSettingsPanelOpen(false)
                }
            }
            row.addView(TextView(this).apply {
                text = name; textSize = 14f
                typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
                setTextColor(Color.rgb(62, 92, 70))
            }, LinearLayout.LayoutParams(0, -2, 1f))
            row.addView(TextView(this).apply {
                text = "${field.eventDuration(id).toInt()} dtk"; textSize = 12f
                setTextColor(Color.rgb(96, 122, 102))
            })
            val lp = LinearLayout.LayoutParams(-1, -2); lp.topMargin = dp(8)
            content.addView(row, lp)
        }
        val stopRow = chipRow(listOf("Hentikan event" to false)) {
            field.debugStopEvent()
            showSettingsPage("debug", preserveScroll = true)
        }
        val lp = LinearLayout.LayoutParams(-2, -2); lp.topMargin = dp(12)
        content.addView(stopRow, lp)
    }

    /** Dialog Field Tambahan: kartu preview tiap field katalog. */
    private fun showFieldDialog() {
        audio.playSfx(AudioAssets.UI_DIALOG_OPEN)
        val scroll = ScrollView(this)
        val list = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(8), dp(16), dp(16))
        }
        scroll.addView(list)
        lateinit var dialog: AlertDialog
        for (def in FieldCatalog.FIELDS) {
            val card = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                background = pill(Color.argb(245, 255, 251, 244), dp(16).toFloat())
                setPadding(dp(12), dp(10), dp(12), dp(12))
                contentDescription = "Pakai field ${def.name}"
                setOnClickListener {
                    audio.playSfx(AudioAssets.UI_CONFIRM)
                    field.setField(def.id)
                    prefsRef.edit().putString("field_id", def.id).apply()
                    dialog.dismiss()
                }
            }
            card.addView(FieldPreviewView(this, def.id),
                LinearLayout.LayoutParams(-1, dp(110)))
            card.addView(TextView(this).apply {
                text = def.name + if (def.id == field.currentField) "  ·  Dipakai" else ""
                textSize = 14.5f
                typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
                setTextColor(Color.rgb(62, 92, 70))
                setPadding(0, dp(8), 0, 0)
            })
            card.addView(TextView(this).apply {
                text = def.desc; textSize = 12f
                setTextColor(Color.rgb(96, 122, 102))
            })
            val lp = LinearLayout.LayoutParams(-1, -2); lp.topMargin = dp(12)
            list.addView(card, lp)
        }
        dialog = AlertDialog.Builder(this)
            .setTitle("Field Tambahan")
            .setView(scroll)
            .setNegativeButton("Tutup") { _, _ ->
                audio.playSfx(AudioAssets.UI_DIALOG_CLOSE)
            }
            .create()
        dialog.setOnDismissListener {
            fieldDialogOpen = false
            if (activeDialog === dialog) activeDialog = null
            updateFloatingButtons()
        }
        activeDialog = dialog
        fieldDialogOpen = true
        updateFloatingButtons()
        dialog.show()
        // Dialog jg opt-out Force Dark (jendela terpisah dr root).
        if (android.os.Build.VERSION.SDK_INT >= 29) {
            dialog.window?.decorView?.isForceDarkAllowed = false
        }
        // Mode bar dialog ngikut toggle (immersive tetep
        // sembunyi pas dialog kebuka).
        dialog.window?.let { applyBarsMode(it) }
    }

    /** Preview field: painter yg sama dgn backdrop live. */
    private class FieldPreviewView(
        context: android.content.Context, private val fieldId: String
    ) : View(context) {
        // Preview di-cache bitmap: paint backdrop penuh cm
        // sekali, scroll dialog tinggal blit (audit 1.16).
        private var cache: android.graphics.Bitmap? = null
        private val clipPath = android.graphics.Path()
        private val clipRect = android.graphics.RectF()

        override fun onDraw(canvas: android.graphics.Canvas) {
            if (width <= 0 || height <= 0) return
            var bmp = cache
            if (bmp == null || bmp.width != width || bmp.height != height) {
                val old = bmp
                bmp = android.graphics.Bitmap.createBitmap(
                    width, height, android.graphics.Bitmap.Config.ARGB_8888)
                val density = resources.displayMetrics.density
                val c = android.graphics.Canvas(bmp)
                clipRect.set(0f, 0f, width.toFloat(), height.toFloat())
                clipPath.reset()
                clipPath.addRoundRect(clipRect, 14f * density,
                    14f * density, android.graphics.Path.Direction.CW)
                c.clipPath(clipPath)
                c.scale(density, density)
                FieldPaint.paint(c, width / density, height / density,
                    fieldId, null, density)
                bmp.prepareToDraw()
                cache = bmp
                old?.recycle()
            }
            canvas.drawBitmap(bmp, 0f, 0f, null)
        }

        override fun onDetachedFromWindow() {
            cache?.recycle()
            cache = null
            super.onDetachedFromWindow()
        }
    }

    /**
     * Baris slider pastel: label + persen di atas, SeekBar
     * hijau pastel di bawahnya, lebar ngikutin panel.
     */
    private fun volumeSliderRow(
        label: String,
        initial: Int,
        onChange: (Int) -> Unit,
        onPersist: ((Int) -> Unit)? = null,
        onRelease: (() -> Unit)? = null
    ): LinearLayout {
        val column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
        }
        header.addView(TextView(this).apply {
            text = label
            textSize = 12.5f
            setTextColor(Color.rgb(96, 122, 102))
        }, LinearLayout.LayoutParams(0, -2, 1f))
        val percent = TextView(this).apply {
            text = "$initial%"
            textSize = 12.5f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            setTextColor(Color.rgb(62, 92, 70))
        }
        header.addView(percent)
        header.setPadding(0, dp(14), 0, 0)
        column.addView(header)
        val green = Color.rgb(125, 190, 140)
        val track = Color.argb(160, 226, 240, 222)
        column.addView(SeekBar(this).apply {
            max = VolumeSetting.MAX
            progress = VolumeSetting.validate(initial)
            progressTintList = android.content.res.ColorStateList
                .valueOf(green)
            progressBackgroundTintList = android.content.res
                .ColorStateList.valueOf(track)
            thumbTintList = android.content.res.ColorStateList
                .valueOf(green)
            contentDescription = label
            setPadding(dp(4), dp(6), dp(4), dp(2))
            setOnSeekBarChangeListener(
                object : SeekBar.OnSeekBarChangeListener {
                    override fun onProgressChanged(
                        bar: SeekBar?, value: Int, fromUser: Boolean
                    ) {
                        percent.text = "$value%"
                        if (fromUser) onChange(value)
                    }

                    override fun onStartTrackingTouch(bar: SeekBar?) {}
                    override fun onStopTrackingTouch(bar: SeekBar?) {
                        // Persist cm pas lepas, bkn tiap step drag.
                        bar?.let { onPersist?.invoke(it.progress) }
                        onRelease?.invoke()
                    }
                }
            )
        }, LinearLayout.LayoutParams(dp(250), -2))
        return column
    }

    /**
     * Status bar + indikator gesture (perintah pemilik):
     * edge-to-edge nyala = bar transparan, field gambar sampe
     * ke belakang bar, kontrol inset aman lewat WindowInsets.
     * Mati = immersive full screen (keputusan pemilik
     * 2026-12-28): bar sembunyi total, field full layar,
     * swipe dr tepi munculin bar sementara lalu sembunyi lg
     * sendiri. Ga ada lg mode bar berwarna (pastel 1.17
     * dihapus). Inset kontrol di mode mati pake ukuran bar
     * ignoring-visibility, jd gear/panel/dialog posisinya
     * sama persis di dua mode + ga lompat pas bar transient
     * muncul/hilang. Pilihan kesimpen, default nyala.
     */
    // API bar transparan ini deprecated di Android 15+
    // (compileSdk 36) krna edge-to-edge dipaksa sistem di
    // sana, jd panggilan ini no-op di HP baru. Di API 26-34
    // justru ini yg ngatur transparansi bar, jd sengaja
    // dipertahanin.
    @Suppress("DEPRECATION")
    private fun setupTransparentBars(root: FrameLayout) {
        root.setOnApplyWindowInsetsListener { _, insets ->
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                val types = WindowInsets.Type.statusBars() or
                    WindowInsets.Type.navigationBars() or
                    WindowInsets.Type.displayCutout()
                // Mode mati (immersive): ukuran bar tetep
                // dihitung walau bar sembunyi, biar kontrol
                // ga lompat pas bar transient muncul/hilang
                // dan ga ketutup bar pas lg tampil.
                val bars = if (edgeToEdge) insets.getInsets(types)
                    else insets.getInsetsIgnoringVisibility(types)
                insetTop = bars.top; insetBottom = bars.bottom
                insetLeft = bars.left; insetRight = bars.right
            } else {
                @Suppress("DEPRECATION")
                insetTop = insets.systemWindowInsetTop
                @Suppress("DEPRECATION")
                insetBottom = insets.systemWindowInsetBottom
                @Suppress("DEPRECATION")
                insetLeft = insets.systemWindowInsetLeft
                @Suppress("DEPRECATION")
                insetRight = insets.systemWindowInsetRight
            }
            applyControlInsets()
            insets
        }
        applyEdgeToEdge(root)
    }

    @Suppress("DEPRECATION")
    private fun applyEdgeToEdge(root: FrameLayout) {
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            // Dua mode sama-sama field full layar di belakang
            // bar; bedanya cm bar tampil transparan atau
            // sembunyi total.
            window.setDecorFitsSystemWindows(false)
        }
        applyBarsMode(window)
        root.requestApplyInsets()
    }

    /**
     * Mode bar buat satu window (activity + dialog, yg
     * jendelanya terpisah): nyala = transparan tampil,
     * mati = immersive sembunyi total, swipe tepi =
     * transient. Bar ga pernah berwarna lg.
     */
    @Suppress("DEPRECATION")
    private fun applyBarsMode(win: android.view.Window) {
        val immersive = EdgeToEdgeSetting.barsMode(edgeToEdge) ==
            EdgeToEdgeSetting.BarsMode.IMMERSIVE_HIDDEN
        win.statusBarColor = Color.TRANSPARENT
        win.navigationBarColor = Color.TRANSPARENT
        if (android.os.Build.VERSION.SDK_INT >= 29) {
            win.isStatusBarContrastEnforced = false
            win.isNavigationBarContrastEnforced = false
        }
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            win.insetsController?.apply {
                setSystemBarsAppearance(
                    WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                        WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS,
                    WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                        WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
                )
                val bars = WindowInsets.Type.statusBars() or
                    WindowInsets.Type.navigationBars()
                if (immersive) {
                    // Swipe dr tepi: bar muncul sementara,
                    // sembunyi lg sendiri (immersive sticky).
                    systemBarsBehavior =
                        WindowInsetsController
                            .BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                    hide(bars)
                } else {
                    systemBarsBehavior =
                        WindowInsetsController.BEHAVIOR_DEFAULT
                    show(bars)
                }
            }
        } else {
            // API 26-29: insetsController/getInsets(Type) blm
            // ada (crash launch, audit 1.16). Jalur lama via
            // flag; mode mati = immersive sticky klasik
            // (swipe tepi munculin bar sementara).
            @Suppress("DEPRECATION")
            win.decorView.systemUiVisibility =
                View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR or
                    View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR or
                    View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                    View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
                    View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or
                    if (immersive)
                        View.SYSTEM_UI_FLAG_FULLSCREEN or
                            View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
                            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                    else 0
        }
    }

    private fun applyControlInsets() {
        if (!::gearButton.isInitialized) return
        (gearButton.layoutParams as FrameLayout.LayoutParams).apply {
            topMargin = insetTop + dp(10)
            marginEnd = insetRight + dp(10)
            gearButton.layoutParams = this
        }
        (fieldButton.layoutParams as FrameLayout.LayoutParams).apply {
            topMargin = insetTop + dp(64)
            marginEnd = insetRight + dp(10)
            fieldButton.layoutParams = this
        }
        (settingsPanel.layoutParams as FrameLayout.LayoutParams).apply {
            topMargin = insetTop + dp(10)
            bottomMargin = insetBottom + dp(10)
            marginEnd = insetRight + dp(10)
            settingsPanel.layoutParams = this
        }
        (petDialog.layoutParams as FrameLayout.LayoutParams).apply {
            bottomMargin = insetBottom + dp(22)
            marginStart = insetLeft + dp(16)
            marginEnd = insetRight + dp(16)
            petDialog.layoutParams = this
        }
        // Info screen: tombol kembali + panel nama inset aman
        // dr status bar/gesture bar, sprite tetep full.
        if (::infoRoot.isInitialized) {
            for (i in 0 until infoRoot.childCount) {
                val child = infoRoot.getChildAt(i)
                val lp = child.layoutParams as? FrameLayout.LayoutParams ?: continue
                when (child.contentDescription?.toString()) {
                    "Kembali ke ladang" -> {
                        lp.topMargin = insetTop + dp(14)
                        lp.marginStart = insetLeft + dp(14)
                        child.layoutParams = lp
                    }
                    "Panel info pet" -> {
                        lp.bottomMargin = insetBottom + dp(22)
                        lp.marginStart = insetLeft + dp(16)
                        lp.marginEnd = insetRight + dp(16)
                        child.layoutParams = lp
                    }
                }
            }
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        // Balik dr recents / dialog sistem nutup bs bikin bar
        // nongol lg di mode immersive; terapin ulang mode bar
        // tiap window dapet fokus lg.
        if (hasFocus) rootRef?.let { applyEdgeToEdge(it) }
    }

    override fun onResume() {
        super.onResume()
        rootRef?.let { applyEdgeToEdge(it) }
        if (infoRoot.visibility == View.VISIBLE) petInfoView.start()
        else field.resume()
        // Audio jalan selama app di depan (termasuk screen
        // info), pause total pas background.
        audio.setEnvironment(field.audioWeights())
        audio.start()
        envHandler.removeCallbacks(envPoll)
        envHandler.post(envPoll)
        // Ringkasan panel + poll debug segar lg abis background.
        if (::settingsPanel.isInitialized &&
            settingsPanel.visibility == View.VISIBLE
        ) {
            showSettingsPage(settingsPage, preserveScroll = true)
        }
    }

    override fun onConfigurationChanged(
        newConfig: android.content.res.Configuration
    ) {
        super.onConfigurationChanged(newConfig)
        if (::settingsPanel.isInitialized &&
            settingsPanel.visibility == View.VISIBLE
        ) {
            showSettingsPage(settingsPage, preserveScroll = true)
        }
        rootRef?.requestApplyInsets()
    }

    override fun onPause() {
        petInfoView.stop()
        field.pause()
        envHandler.removeCallbacks(envPoll)
        debugHandler.removeCallbacks(debugPoll)
        audio.stop()
        super.onPause()
    }

    override fun onDestroy() {
        debugHandler.removeCallbacks(debugPoll)
        envHandler.removeCallbacks(envPoll)
        activeDialog?.dismiss()
        activeDialog = null
        audio.release()
        super.onDestroy()
    }

    private fun showLicense() {
        val license = runCatching {
            assets.open("pitterpat-LICENSE.txt").bufferedReader().readText()
        }.getOrDefault("Lisensi tidak ditemukan.")
        val audioCredits = runCatching {
            assets.open("audio-LICENSES.txt").bufferedReader().readText()
        }.getOrDefault("")
        val text = license + "\n\n" + audioCredits
        activeDialog = AlertDialog.Builder(this)
            .setTitle("Pitterpat · GNU GPL v3")
            .setMessage(text)
            .setPositiveButton("Tutup", null)
            .show()
        activeDialog?.window?.let { applyBarsMode(it) }
    }
}
