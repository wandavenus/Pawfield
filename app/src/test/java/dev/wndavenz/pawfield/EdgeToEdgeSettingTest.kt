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
    fun kunciPersistStabil() {
        assertEquals("edge_to_edge", EdgeToEdgeSetting.PREF_KEY)
    }
}
