package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Pin skala render sprite: hewan jauh (kecil, ngadep atas) dirender
 * di skala tujuannya, bkn skala penuh yg ke-downscale ~2x pas
 * digambar sampe outline-nya kebaca putih di device (2026-12-28).
 */
class SpriteScaleTest {

    @Test
    fun farAnimalRendersNearDestSize() {
        // Mi 9T: baseW ~165dp, density 2.75, depthScale jauh 0.42
        // -> lebar tujuan ~190px, skala 1:1 = 76.
        val scale = spriteRenderScale(190f, cap = 151f)
        assertEquals(78f, scale, 0.01f)
        // Canvas mesin (scale*2.5) ga boleh jauh lbh gede dr tujuan.
        assertTrue(scale * 2.5f < 190f * 1.1f)
    }

    @Test
    fun nearAnimalCappedAtOldScale() {
        // Hewan dekat tujuan ~520px, 1:1 = 208, dicap skala lama.
        assertEquals(151f, spriteRenderScale(520f, cap = 151f), 0.01f)
    }

    @Test
    fun quantizedAndFloored() {
        assertEquals(44f, spriteRenderScale(10f, cap = 151f), 0.01f)
        // Langkah 6: perubahan kecil ga ganti skala (bitmap awet).
        assertEquals(
            spriteRenderScale(195f, cap = 151f),
            spriteRenderScale(200f, cap = 151f), 0.01f
        )
    }
}
