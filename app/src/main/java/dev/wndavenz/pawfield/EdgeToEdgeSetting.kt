package dev.wndavenz.pawfield

/**
 * Toggle edge-to-edge di Pengaturan > Umum (perintah pemilik
 * 2026-12-28). Nyala = status bar + gesture bar transparan,
 * field gambar sampe belakang bar (perilaku 1.14-1.16).
 * Mati = bar sistem normal ga transparan, field ga gambar
 * ke belakang bar. Default nyala; pilihan kesimpen.
 */
object EdgeToEdgeSetting {
    const val PREF_KEY = "edge_to_edge"
    const val DEFAULT = true

    /** Belum pernah disimpen (null) balik default nyala. */
    fun resolve(stored: Boolean?): Boolean = stored ?: DEFAULT
}
