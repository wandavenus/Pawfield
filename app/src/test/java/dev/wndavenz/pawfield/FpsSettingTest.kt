package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Test

class FpsSettingTest {
    @Test
    fun defaultIs45() {
        assertEquals(45, FpsSetting.DEFAULT)
        assertEquals(45, FpsSetting.validate(0))
        assertEquals(45, FpsSetting.validate(-30))
        assertEquals(45, FpsSetting.validate(24))
        assertEquals(45, FpsSetting.validate(120))
    }

    @Test
    fun optionsPassThrough() {
        assertEquals(30, FpsSetting.validate(30))
        assertEquals(45, FpsSetting.validate(45))
        assertEquals(60, FpsSetting.validate(60))
    }

    @Test
    fun intervalsMatchFps() {
        assertEquals(1f / 30f, FpsSetting.intervalSeconds(30), 0.0001f)
        assertEquals(1f / 45f, FpsSetting.intervalSeconds(45), 0.0001f)
        assertEquals(1f / 60f, FpsSetting.intervalSeconds(60), 0.0001f)
        // Nilai rusak jatuh ke interval default, bkn nol/negatif.
        assertEquals(1f / 45f, FpsSetting.intervalSeconds(0), 0.0001f)
    }
}
