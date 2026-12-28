package dev.wndavenz.pawfield

import kotlin.math.exp
import kotlin.math.max
import kotlin.math.min

/**
 * Logika kamera fokus (tracking camera, permintaan pemilik
 * 2026-12-28): pencet hewan -> kamera zoom-in halus + ngikutin
 * hewan itu selagi dia tetep beraktivitas biasa; pencet layar
 * di mana aja -> zoom-out balik. Fungsi murni di sini biar
 * bs di-unit-test tanpa Android.
 *
 * Koordinat dunia = dp ladang (sama kek FieldView). Kamera =
 * pusat dunia ([cx], [cy]) + [zoom]; titik dunia (x, y) tampil
 * di layar ((x - cx) * zoom + W/2, (y - cy) * zoom + H/2).
 */
object FocusCamera {
    const val MIN_ZOOM = 1.55f
    const val MAX_ZOOM = 2.6f

    /** Lebar hewan terfokus yg ditargetkan, fraksi lebar layar. */
    const val TARGET_WIDTH_FRACTION = 0.62f

    /**
     * Zoom tujuan buat hewan selebar [animalWidthDp] di layar
     * selebar [screenWidthDp]: hewan gede di depan zoom-nya
     * dikit, hewan kecil/jauh (cat) zoom-nya lbh dalem, selalu
     * di dlm [MIN_ZOOM]..[MAX_ZOOM].
     */
    fun targetZoom(animalWidthDp: Float, screenWidthDp: Float): Float {
        if (animalWidthDp <= 0f || screenWidthDp <= 0f) return MIN_ZOOM
        val exact = TARGET_WIDTH_FRACTION * screenWidthDp / animalWidthDp
        return exact.coerceIn(MIN_ZOOM, MAX_ZOOM)
    }

    /**
     * Pusat kamera diklem biar viewport zoom ga pernah keluar
     * ladang: tepi dunia selalu nutup layar, ga ada area kosong
     * di luar backdrop. Zoom <= 1 = pusat layar persis.
     */
    fun clampCenter(
        cx: Float, cy: Float, screenW: Float, screenH: Float, zoom: Float
    ): FloatArray {
        if (zoom <= 1f) return floatArrayOf(screenW / 2f, screenH / 2f)
        val halfW = screenW / (2f * zoom)
        val halfH = screenH / (2f * zoom)
        return floatArrayOf(
            cx.coerceIn(halfW, max(halfW, screenW - halfW)),
            cy.coerceIn(halfH, max(halfH, screenH - halfH))
        )
    }

    /**
     * Smoothing eksponensial frame-rate independent: nilai
     * mendekati target tanpa overshoot, [rate] per detik.
     * Dipake buat zoom + pusat kamera biar geraknya halus dan
     * hewan ga pernah snap/teleport di frame.
     */
    fun smooth(current: Float, target: Float, dt: Float, rate: Float): Float {
        if (dt <= 0f) return current
        val k = 1f - exp(-rate * dt)
        return current + (target - current) * k
    }

    /** Titik layar (dp) -> titik dunia (dp) di kamera skrng. */
    fun screenToWorld(
        sx: Float, sy: Float, cx: Float, cy: Float,
        screenW: Float, screenH: Float, zoom: Float
    ): FloatArray {
        val z = max(0.01f, zoom)
        return floatArrayOf(
            cx + (sx - screenW / 2f) / z,
            cy + (sy - screenH / 2f) / z
        )
    }

    // ---------- teken lama buat masuk fokus ----------
    // Spek pemilik 2026-12-28: teken hewan 1 detik -> zoom
    // fokus (awalnya 2 detik, dipendekin atas koreksi pemilik).
    // Selama ditahan kamera zoom pelan sbg tanda ngisi, pas
    // 1 detik zoom cepet tp halus sampe fokus penuh. Lepas
    // sblm 1 detik = batal balik normal. Ketuk singkat tetep
    // trick langsung kek sblmnya.

    /** Lama teken sampe fokus commit, detik. */
    const val HOLD_SECONDS = 1f

    /** Lepas lbh cepet dr ini = ketuk biasa (trick). */
    const val TAP_SECONDS = 0.4f

    /**
     * Fraksi perjalanan zoom yg ditempuh selama fase tahan.
     * Sedikit lbh kecil dr era 2 detik (0,38) krna fase tahannya
     * skrng cm 1 detik: zoom ngisinya tetep kerasa, tp
     * kecepatannya ga nyentak pas commit.
     */
    const val HOLD_ZOOM_FRACTION = 0.34f

    /** Progres tahan 0..1 dr lama teken. */
    fun holdProgress(heldSeconds: Float): Float =
        (heldSeconds / HOLD_SECONDS).coerceIn(0f, 1f)

    fun holdCommitted(heldSeconds: Float): Boolean =
        heldSeconds >= HOLD_SECONDS

    /**
     * Zoom selama fase tahan: dr 1 naik pelan ke
     * [HOLD_ZOOM_FRACTION] perjalanan menuju [focusZoom],
     * easing smoothstep biar awalnya lembut kerasa ngisi.
     */
    fun holdZoom(focusZoom: Float, heldSeconds: Float): Float {
        val p = holdProgress(heldSeconds)
        val eased = p * p * (3f - 2f * p)
        return 1f + (focusZoom - 1f) * HOLD_ZOOM_FRACTION * eased
    }

    enum class ReleaseAction { TRICK, CANCEL, COMMITTED }

    /** Lepas jari sesudah [heldSeconds]: trick, batal, atw udh commit. */
    fun releaseAction(heldSeconds: Float): ReleaseAction = when {
        heldSeconds >= HOLD_SECONDS -> ReleaseAction.COMMITTED
        heldSeconds <= TAP_SECONDS -> ReleaseAction.TRICK
        else -> ReleaseAction.CANCEL
    }

    /** Titik dunia (dp) -> titik layar (dp), kebalikan di atas. */
    fun worldToScreen(
        wx: Float, wy: Float, cx: Float, cy: Float,
        screenW: Float, screenH: Float, zoom: Float
    ): FloatArray = floatArrayOf(
        (wx - cx) * zoom + screenW / 2f,
        (wy - cy) * zoom + screenH / 2f
    )
}

/**
 * Gestur screen info pet: geser = muter sprite ngikutin jari,
 * ketuk doang = emote. Murni biar bs di-unit-test.
 */
object PetGesture {
    /** Radian yaw per dp geseran horizontal. */
    const val YAW_PER_DP = 0.011f

    /** Geser sejauh ini (dp) masi dihitung ketuk, bkn drag. */
    const val TAP_SLOP_DP = 14f

    /** Ketuk lbh lama dr ini (ms) bkn ketuk lagi. */
    const val TAP_MAX_MS = 350L

    fun yawAfterDrag(yaw: Float, dxDp: Float): Float = yaw + dxDp * YAW_PER_DP

    fun isTap(dxDp: Float, dyDp: Float, durationMs: Long): Boolean =
        durationMs <= TAP_MAX_MS &&
            dxDp * dxDp + dyDp * dyDp <= TAP_SLOP_DP * TAP_SLOP_DP

    /**
     * Inersia abis jari lepas: kecepatan yaw (rad/detik) meluruh
     * eksponensial, sprite berhenti di yaw terakhir, ga muter
     * sendiri terus.
     */
    fun decayYawVelocity(velocity: Float, dt: Float): Float {
        if (dt <= 0f) return velocity
        val v = velocity * exp(-3.2f * dt)
        return if (kotlin.math.abs(v) < 0.02f) 0f else v
    }
}

/**
 * Visibilitas dialog ngambang info pet di ladang: cm tampil
 * pas ada hewan terfokus DAN screen info pet lg ga kebuka.
 * Bug 1.6: dialog ga ilang pas masuk screen info (elevation
 * dialog di atas infoRoot), jd state-nya dipin di sini +
 * di-unit-test.
 */
object PetDialogVisibility {
    fun shouldShow(
        hasFocus: Boolean,
        infoScreenOpen: Boolean,
        settingsPanelOpen: Boolean = false
    ): Boolean =
        hasFocus && !infoScreenOpen && !settingsPanelOpen
}

/**
 * Tombol melayang gear + Field Tambahan: cm tampil di ladang
 * bersih. Pas panel pengaturan / dialog Field Tambahan /
 * screen info pet kebuka dia sembunyi, biar ga nongol di
 * dalam/di atas panel (screenshot pemilik 1.14: gear di
 * header panel, bunga nempel tepi kartu Umum). Balik muncul
 * pas semuanya ketutup. Murni biar bs di-unit-test.
 */
object FloatingButtonsVisibility {
    fun shouldShow(
        settingsPanelOpen: Boolean,
        fieldDialogOpen: Boolean,
        infoScreenOpen: Boolean
    ): Boolean =
        !settingsPanelOpen && !fieldDialogOpen && !infoScreenOpen
}

/**
 * Urutan tombol back, persis perilaku lama onBackPressed:
 * screen info dl, trus subhalaman settings balik ke daftar
 * judul, trus panel nutup, trus keluar zoom fokus, terakhir
 * keluar app. Dipisah murni biar bs di-unit-test semua
 * kombinasinya pas migrasi ke OnBackInvokedCallback.
 */
object BackNavigation {
    enum class Action {
        CLOSE_INFO, SETTINGS_PAGE_BACK, CLOSE_SETTINGS,
        CLEAR_FOCUS, EXIT
    }

    fun decide(
        infoScreenOpen: Boolean,
        settingsPanelOpen: Boolean,
        settingsSubpageOpen: Boolean,
        hasPetFocus: Boolean
    ): Action = when {
        infoScreenOpen -> Action.CLOSE_INFO
        settingsPanelOpen && settingsSubpageOpen ->
            Action.SETTINGS_PAGE_BACK
        settingsPanelOpen -> Action.CLOSE_SETTINGS
        hasPetFocus -> Action.CLEAR_FOCUS
        else -> Action.EXIT
    }
}

/**
 * Scrim penutup panel pengaturan: tampil cm pas panel kebuka
 * di ladang. Pencet scrim (di mana aja di luar panel) nutup
 * panel; sentuhannya ga diterusin ke ladang. Pas screen info
 * pet kebuka panel wajib ketutup, scrim ikut sembunyi.
 * Murni biar bs di-unit-test.
 */
object SettingsPanelVisibility {
    fun shouldShowScrim(panelOpen: Boolean, infoScreenOpen: Boolean): Boolean =
        panelOpen && !infoScreenOpen
}
