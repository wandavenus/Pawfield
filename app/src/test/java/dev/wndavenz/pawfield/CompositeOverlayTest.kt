package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * Pin gabungan dim cuaca + tint waktu jd satu rect (1.4, raster
 * software): hasil composite satu warna gabungan hrs sama dgn dua
 * rect berurutan, biar look malam/hujan ga berubah.
 */
class CompositeOverlayTest {

    private fun argb(a: Float, r: Int, g: Int, b: Int) =
        ((a * 255).roundToInt() shl 24) or (r shl 16) or (g shl 8) or b

    /** Composite src-over satu warna di atas pixel opaque. */
    private fun over(dst: IntArray, src: Int): IntArray {
        val a = (src ushr 24) / 255f
        return IntArray(3) { i ->
            val s = (src ushr (16 - i * 8)) and 0xFF
            (s * a + dst[i] * (1f - a)).roundToInt()
        }
    }

    @Test
    fun combinedMatchesSequential() {
        // Malam + hujan dr video pemilik: dim hujan lalu tint malam.
        val dim = argb(0.16f, 90, 110, 132)
        val tint = argb(0.50f, 16, 26, 70)
        val combined = compositeOverlay(dim, tint)
        val grounds = arrayOf(
            intArrayOf(147, 211, 156), intArrayOf(60, 60, 66),
            intArrayOf(240, 230, 210), intArrayOf(20, 30, 25)
        )
        for (ground in grounds) {
            val sequential = over(over(ground, dim), tint)
            val single = over(ground, combined)
            for (i in 0..2) {
                assertTrue(
                    "channel $i: ${sequential[i]} vs ${single[i]}",
                    abs(sequential[i] - single[i]) <= 1
                )
            }
        }
    }

    @Test
    fun identityCases() {
        val tint = argb(0.5f, 16, 26, 70)
        assertEquals(tint, compositeOverlay(0, tint))
        assertEquals(tint, compositeOverlay(tint, 0))
        assertEquals(0, compositeOverlay(0, 0))
    }
}
