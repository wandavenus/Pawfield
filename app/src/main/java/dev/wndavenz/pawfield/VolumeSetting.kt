package dev.wndavenz.pawfield

/**
 * Volume musik + sfx dr 2 slider menu pengaturan (permintaan
 * pemilik 2026-12-28). Nilai slider 0..100, 0 = bisu total
 * kategori itu. Default musik di bawah sfx: musik/ambience
 * itu latar, sfx itu foreground (skill audio-mixing-mastering:
 * background jauh di bawah foreground).
 */
object VolumeSetting {
    const val MIN = 0
    const val MAX = 100
    const val DEFAULT_MUSIC = 55
    const val DEFAULT_SFX = 80
    const val PREF_KEY_MUSIC = "volume_music"
    const val PREF_KEY_SFX = "volume_sfx"

    /** Nilai simpanan rusak/kelewat batas diklem, bkn dibuang. */
    fun validate(value: Int): Int = value.coerceIn(MIN, MAX)

    /**
     * Slider -> gain linear. Kurva kuadrat biar separuh slider
     * kerasa separuh kenceng di kuping (persepsi loudness
     * logaritmik), dan ujung bawahnya halus buat latar pelan.
     */
    fun gain(value: Int): Float {
        val t = validate(value) / 100f
        return t * t
    }
}

/**
 * Pemetaan aset audio final hasil sorting pemilik
 * (2026-12-28). Duplikat per kategori = variasi acak biar
 * ga monoton. Semua aset CC0, sumber + lisensi dicatat di
 * assets/audio-LICENSES.txt.
 */
object AudioAssets {
    const val MUSIC_DAY = "music_day"
    val CRICKETS = arrayOf("crickets_a", "crickets_b", "crickets_c")
    val BIRDS = arrayOf("birds_a", "birds_b")
    val RAIN = arrayOf("rain_a", "rain_b")
    val WIND = arrayOf("wind_a", "wind_b")

    /** Sfx per hewan (id ladang -> variasi file). */
    val PET_SFX: Map<String, Array<String>> = mapOf(
        "dudul" to arrayOf("wolf"),
        "steve" to arrayOf("fox_a", "fox_b"),
        "alex" to arrayOf("bunny"),
        "villager" to arrayOf("capy_a", "capy_b", "capy_c"),
        "cat" to arrayOf("cat_a", "cat_b")
    )

    const val UI_CLICK = "ui_click"
    const val UI_DIALOG_OPEN = "ui_dialog_open"
    const val UI_DIALOG_CLOSE = "ui_dialog_close"
    const val UI_ZOOM_IN = "ui_zoom_in"
    const val UI_PANEL_OPEN = "ui_panel_open"
    const val UI_PANEL_CLOSE = "ui_panel_close"
    const val UI_CONFIRM = "ui_confirm"
    const val UI_TAP_PET = "ui_tap_pet"
    const val EMOTE = "emote_marimba"

    val ALL_SFX: Array<String> =
        PET_SFX.values.flatMap { it.toList() }.toTypedArray() + arrayOf(
            UI_CLICK, UI_DIALOG_OPEN, UI_DIALOG_CLOSE, UI_ZOOM_IN,
            UI_PANEL_OPEN, UI_PANEL_CLOSE, UI_CONFIRM, UI_TAP_PET, EMOTE
        )

    /** Bobot target loop dr keadaan lingkungan ladang. */
    data class LoopWeights(
        val music: Float, val crickets: Float, val birds: Float,
        val rain: Float, val wind: Float
    )

    /**
     * Siang musik Sunflower, malam TANPA musik cukup jangkrik
     * (keputusan pemilik). Burung siang cerah, hujan/angin
     * ngikutin cuaca. Semua 0..1, crossfade-nya di engine.
     */
    fun loopWeights(
        darkness: Float, clear: Float, cloudy: Float,
        drizzle: Float, rain: Float, windy: Float
    ): LoopWeights {
        val dark = darkness.coerceIn(0f, 1f)
        val precip = (drizzle * 0.45f + rain).coerceIn(0f, 1f)
        return LoopWeights(
            music = (1f - dark) * (1f - precip * 0.55f),
            crickets = dark * (1f - precip * 0.8f),
            birds = (clear + cloudy * 0.6f).coerceIn(0f, 1f) *
                (1f - dark) * (1f - precip),
            rain = precip,
            wind = windy.coerceIn(0f, 1f)
        )
    }
}
