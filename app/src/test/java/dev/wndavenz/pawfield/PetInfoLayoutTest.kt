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

    @Test
    fun landscapeSpriteFitsHeight() {
        // Audit 1.16: landscape 852x392 sprite ga boleh
        // kepotong atas/bawah.
        val spriteW = PetInfoView.spriteWidthDp(852f, 392f)
        val spriteH = spriteW * 2.35f / 2.5f
        val groundY = 392f * PetInfoView.GROUND_FRACTION
        assertTrue(groundY - spriteH * 0.74f > 0f)
        assertTrue(groundY + spriteH * 0.26f < 392f)
        // Portrait tetep 92% lebar.
        assertEquals(392f * 0.92f, PetInfoView.spriteWidthDp(392f, 852f), 0.01f)
    }
}
