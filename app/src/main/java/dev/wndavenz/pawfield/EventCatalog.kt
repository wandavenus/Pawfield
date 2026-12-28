package dev.wndavenz.pawfield

/**
 * Katalog event sosial: 5 event gede lama + 4 event mini
 * (1.19). Satu antrian buat semua; jeda antar event acak
 * 15–30 detik (keputusan pemilik 2026-12-28, sblmnya
 * 45–120). Pengecualian tunda (trick jalan, gelap, hujan
 * buat piknik/lomba) tetep di FieldView.
 */
object EventCatalog {
    val DURATIONS: Map<String, Float> = linkedMapOf(
        "picnic" to 34f, "parade" to 28f, "chase" to 20f,
        "nap" to 26f, "race" to 18f,
        "chat" to 12f, "joke" to 14f,
        "greet" to 10f, "story" to 16f
    )

    val TYPES: List<Pair<String, String>> = listOf(
        "picnic" to "Piknik Bareng", "parade" to "Parade",
        "chase" to "Kejar-kejaran", "nap" to "Tidur Bareng",
        "race" to "Lomba Lari",
        "chat" to "Ngobrol Berdua", "joke" to "Becanda Bareng",
        "greet" to "Saling Sapa", "story" to "Duduk Cerita"
    )

    /** Event mini: cm peserta (ev.order) yg dikontrol. */
    val MINI: Set<String> = setOf("chat", "joke", "greet", "story")

    /** Jumlah peserta tiap event mini. */
    fun participants(type: String): Int = when (type) {
        "chat", "greet" -> 2
        "joke", "story" -> 3
        else -> 5
    }

    const val DELAY_MIN = 15f
    const val DELAY_SPAN = 15f

    /** Jeda sblm event berikutnya; [r] acak [0,1) -> 15–30 dtk. */
    fun delaySeconds(r: Float): Float =
        DELAY_MIN + r.coerceIn(0f, 1f) * DELAY_SPAN
}
