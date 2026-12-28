package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class EdgeToEdgeSettingTest {
    @Test
    fun defaultNyala() {
        assertTrue(EdgeToEdgeSetting.DEFAULT)
        assertTrue(EdgeToEdgeSetting.resolve(null))
    }

    @Test
    fun pilihanKesimpenDihormati() {
        assertTrue(EdgeToEdgeSetting.resolve(true))
        assertFalse(EdgeToEdgeSetting.resolve(false))
    }

    @Test
    fun modeBarPerPosisiToggle() {
        // Nyala: bar transparan tampil. Mati: immersive
        // sembunyi total (bkn bar berwarna, keputusan
        // pemilik 2026-12-28).
        assertEquals(
            EdgeToEdgeSetting.BarsMode.TRANSPARENT,
            EdgeToEdgeSetting.barsMode(true)
        )
        assertEquals(
            EdgeToEdgeSetting.BarsMode.IMMERSIVE_HIDDEN,
            EdgeToEdgeSetting.barsMode(false)
        )
    }

    @Test
    fun kunciPersistStabil() {
        assertEquals("edge_to_edge", EdgeToEdgeSetting.PREF_KEY)
    }
}
