package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Pin ukuran tampil sprite screen info: 92% lebar layar
 * (digedein dr 78%), canvas sprite ga nabrak tombol back di
 * atas maupun panel nama/status di bawah di Mi 9T 392x852dp.
 */
class PetInfoLayoutTest {

    @Test
    fun spriteIs92PercentWideAndClearOfUi() {
        assertEquals(0.92f, PetInfoView.SPRITE_WIDTH_FRACTION, 0.001f)
        val w = 392f
        val h = 852f
        val spriteW = w * PetInfoView.SPRITE_WIDTH_FRACTION
        val spriteH = spriteW * 2.35f / 2.5f
        val groundY = h * PetInfoView.GROUND_FRACTION
        val top = groundY - spriteH * 0.74f
        val bottom = top + spriteH
        // Tombol back: margin 14dp + tinggi ~38dp.
        assertTrue("top $top", top > 64f)
        // Panel bawah: margin 22dp + tinggi ~105dp dr bawah.
        assertTrue("bottom $bottom", bottom < h - 127f)
        // Margin kiri/kanan simetris, masi ada napas.
        assertTrue((w - spriteW) / 2f >= 12f)
    }
}
