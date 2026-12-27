package dev.wndavenz.pawfield

/**
 * Pilihan manual laju render sprite (permintaan pemilik 02.55 WIB).
 * Ini bkn adaptif otomatis: adaptif tetep mati, pemilik yg milih
 * 30 / 45 / 60. Default 45 = tuning yg udh ALL PASS di device.
 * FPS cm ngatur seberapa sering pose sprite dirender ulang;
 * kecepatan jalan/trick/event dunia ga berubah.
 */
object FpsSetting {
    val OPTIONS = intArrayOf(30, 45, 60)
    const val DEFAULT = 45
    const val PREFS_NAME = "pawfield"
    const val PREF_KEY = "sprite_fps"

    /** Nilai simpanan apa pun yg ga persis salah satu opsi balik default. */
    fun validate(value: Int): Int = if (value in OPTIONS) value else DEFAULT

    fun intervalSeconds(fps: Int): Float = 1f / validate(fps)
}
