package dev.wndavenz.pawfield

/**
 * Toggle edge-to-edge di Pengaturan > Umum (perintah pemilik
 * 2026-12-28). Nyala = status bar + gesture bar transparan,
 * field gambar sampe belakang bar (perilaku 1.14-1.16).
 * Mati = immersive full screen: bar sembunyi total, swipe
 * dr tepi munculin sementara lalu sembunyi lg sendiri
 * (keputusan pemilik 2026-12-28, gantiin bar pastel 1.17).
 * Default nyala; pilihan kesimpen.
 */
object EdgeToEdgeSetting {
    const val PREF_KEY = "edge_to_edge"
    const val DEFAULT = true

    /** Cara bar sistem ditampilin per posisi toggle. */
    enum class BarsMode {
        /** Bar transparan, field gambar ke belakangnya. */
        TRANSPARENT,

        /** Bar sembunyi total, swipe tepi = transient. */
        IMMERSIVE_HIDDEN
    }

    /** Belum pernah disimpen (null) balik default nyala. */
    fun resolve(stored: Boolean?): Boolean = stored ?: DEFAULT

    fun barsMode(edgeToEdgeOn: Boolean): BarsMode =
        if (edgeToEdgeOn) BarsMode.TRANSPARENT
        else BarsMode.IMMERSIVE_HIDDEN
}
