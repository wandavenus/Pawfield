package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Pin pace adaptif screen info (resep web Pitterpat): mulai
 * skala 240 fine=0, turun klo biaya render lewat budget FPS
 * pilihan, naik lg klo longgar, lantai 192 di Mi 9T.
 */
class PetInfoPaceTest {

    private fun feed(pace: PetInfoPace, ms: Float, fps: Int, max: Float, n: Int) {
        repeat(n) { pace.onRender(ms, fps, max) }
    }

    @Test
    fun startsAt240AndStaysAt45Fps() {
        val pace = PetInfoPace()
        assertEquals(240f, pace.currentScale(320f), 0.01f)
        // Skala 240 estimasi raster ~17ms di Mi 9T, budget
        // 45fps = 20,4ms: ga perlu turun.
        feed(pace, 17f, fps = 45, max = 320f, n = 12)
        assertEquals(240f, pace.scale, 0.01f)
    }

    @Test
    fun dropsFor60Fps() {
        val pace = PetInfoPace()
        pace.currentScale(320f)
        // Budget 60fps = 15,3ms; 17ms lewat, skala turun
        // bertahap ke kisaran web Huge adaptif (218-240).
        feed(pace, 17f, fps = 60, max = 320f, n = 4)
        assertTrue("scale ${pace.scale}", pace.scale in 216f..234f)
    }

    @Test
    fun floorIs192() {
        val pace = PetInfoPace()
        pace.currentScale(320f)
        // Render semahal apa pun ga boleh nurunin di bawah
        // lantai 80% dr 240, sprite jangan ancur.
        feed(pace, 65f, fps = 60, max = 320f, n = 80)
        assertEquals(192f, pace.scale, 0.01f)
    }

    @Test
    fun recoversWhenCheap() {
        val pace = PetInfoPace()
        pace.currentScale(320f)
        feed(pace, 65f, fps = 60, max = 320f, n = 40)
        assertTrue(pace.scale < 240f)
        // Biaya turun drastis (mis. FPS diganti 30): skala
        // naik lg pelan sampe cap, ga lompat.
        feed(pace, 5f, fps = 30, max = 320f, n = 80)
        assertEquals(240f, pace.scale, 0.01f)
    }

    @Test
    fun smallScreenNotForcedUp() {
        val pace = PetInfoPace()
        // Layar kecil nominal skala 180: pace mulai di situ,
        // ga dipaksa ke 240.
        assertEquals(180f, pace.currentScale(180f), 0.01f)
        feed(pace, 5f, fps = 45, max = 180f, n = 40)
        assertEquals(180f, pace.scale, 0.01f)
    }

    @Test
    fun resetRestartsAtCap() {
        val pace = PetInfoPace()
        pace.currentScale(320f)
        feed(pace, 65f, fps = 60, max = 320f, n = 40)
        assertTrue(pace.scale < 240f)
        pace.reset()
        assertEquals(240f, pace.currentScale(320f), 0.01f)
    }

    @Test
    fun capBelowMinScaleDoesNotThrow() {
        // Audit 1.16: cap < MIN_SCALE (144) dl bikin
        // coerceIn(floor, cap) range kosong -> throw.
        val pace = PetInfoPace()
        assertEquals(100f, pace.currentScale(100f), 0.01f)
        feed(pace, 65f, fps = 60, max = 100f, n = 40)
        assertTrue(pace.scale <= 100f)
        feed(pace, 5f, fps = 30, max = 100f, n = 40)
        assertTrue(pace.scale <= 100f)
    }
}
