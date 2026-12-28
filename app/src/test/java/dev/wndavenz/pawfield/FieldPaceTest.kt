package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Pin pace adaptif ladang + zoom: mulai kualitas penuh, fine
 * mati dl klo batch lewat budget, sharp turun sampe lantai
 * 0,65, pulih lg klo longgar. Subjek zoom skala 320 fine=1
 * (~65ms) kena langkah cepat.
 */
class FieldPaceTest {

    private fun feed(pace: FieldPace, ms: Float, fps: Int, n: Int) {
        repeat(n) { pace.onBatch(ms, fps) }
    }

    @Test
    fun normalFieldStaysFullQuality() {
        val pace = FieldPace()
        assertTrue(pace.fine)
        assertEquals(1f, pace.sharp, 0.001f)
        // Batch ladang normal ~13ms: muat budget 45 (20,4ms)
        // maupun 60 (15,3ms), kualitas ga disentuh.
        feed(pace, 13f, fps = 45, n = 20)
        assertTrue(pace.fine)
        assertEquals(1f, pace.sharp, 0.001f)
        feed(pace, 13f, fps = 60, n = 20)
        assertTrue(pace.fine)
        assertEquals(1f, pace.sharp, 0.001f)
    }

    @Test
    fun zoomSubjectFastPath() {
        val pace = FieldPace()
        // Satu batch zoom ~70ms langsung: fine mati + sharp
        // turun ke kisaran 0,7 (subjek 320 -> ~224).
        pace.onBatch(70f, fps = 45)
        assertFalse(pace.fine)
        assertTrue("sharp ${pace.sharp}", pace.sharp in 0.65f..0.72f)
    }

    @Test
    fun fineOffBeforeSharpDrops() {
        val pace = FieldPace()
        // Batch 18ms di 60fps (budget 15,3ms): lewat tp ga
        // sampe 2x, jd fine mati dl, sharp tetep 1,0.
        feed(pace, 18f, fps = 60, n = 4)
        assertFalse(pace.fine)
        assertEquals(1f, pace.sharp, 0.001f)
    }

    @Test
    fun sharpFloorIs065() {
        val pace = FieldPace()
        // Batch semahal apa pun sharp ga di bawah lantai.
        feed(pace, 40f, fps = 60, n = 80)
        assertFalse(pace.fine)
        assertEquals(0.65f, pace.sharp, 0.001f)
    }

    @Test
    fun recoversAfterZoomOut() {
        val pace = FieldPace()
        pace.onBatch(70f, fps = 45)
        assertFalse(pace.fine)
        assertTrue(pace.sharp < 1f)
        // Balik ladang normal fine=0 batch ~3ms: sharp naik
        // pelan ke 1,0, trus fine nyala lg.
        feed(pace, 3f, fps = 45, n = 200)
        assertEquals(1f, pace.sharp, 0.001f)
        assertTrue(pace.fine)
    }

    @Test
    fun fineNotRestoredWhileExpensive() {
        val pace = FieldPace()
        pace.onBatch(70f, fps = 45)
        // Masi zoom: batch ~17ms muat budget 45 tp fine=1
        // diprediksi ~4x, jd fine tetep mati, sharp stabil.
        feed(pace, 17f, fps = 45, n = 40)
        assertFalse(pace.fine)
        assertTrue("sharp ${pace.sharp}", pace.sharp in 0.65f..0.75f)
    }
}
