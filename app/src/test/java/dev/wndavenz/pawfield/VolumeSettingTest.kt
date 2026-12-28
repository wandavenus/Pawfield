package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class VolumeSettingTest {
    @Test
    fun validateClampsOutOfRange() {
        assertEquals(0, VolumeSetting.validate(-5))
        assertEquals(100, VolumeSetting.validate(250))
        assertEquals(55, VolumeSetting.validate(55))
    }

    @Test
    fun gainZeroIsMuteAndFullIsUnity() {
        assertEquals(0f, VolumeSetting.gain(0), 0.0001f)
        assertEquals(1f, VolumeSetting.gain(100), 0.0001f)
        assertEquals(0.25f, VolumeSetting.gain(50), 0.0001f)
    }

    @Test
    fun defaultMusicBelowSfx() {
        assertTrue(
            VolumeSetting.gain(VolumeSetting.DEFAULT_MUSIC) <
                VolumeSetting.gain(VolumeSetting.DEFAULT_SFX)
        )
    }

    @Test
    fun dayMusicNightCricketsOnly() {
        val day = AudioAssets.loopWeights(
            darkness = 0f, clear = 1f, cloudy = 0f,
            drizzle = 0f, rain = 0f, windy = 0f
        )
        assertEquals(1f, day.music, 0.0001f)
        assertEquals(0f, day.crickets, 0.0001f)
        assertEquals(1f, day.birds, 0.0001f)

        val night = AudioAssets.loopWeights(
            darkness = 1f, clear = 1f, cloudy = 0f,
            drizzle = 0f, rain = 0f, windy = 0f
        )
        // Malam TANPA musik, jangkrik aja (keputusan pemilik).
        assertEquals(0f, night.music, 0.0001f)
        assertEquals(1f, night.crickets, 0.0001f)
        assertEquals(0f, night.birds, 0.0001f)
    }

    @Test
    fun rainAndWindFollowWeather() {
        val storm = AudioAssets.loopWeights(
            darkness = 0f, clear = 0f, cloudy = 0f,
            drizzle = 0f, rain = 1f, windy = 1f
        )
        assertEquals(1f, storm.rain, 0.0001f)
        assertEquals(1f, storm.wind, 0.0001f)
        assertEquals(0f, storm.birds, 0.0001f)
        assertTrue(storm.music < 0.5f)
    }

    @Test
    fun everyPetHasSfxAndAllSfxListedOnce() {
        for (pet in listOf("dudul", "steve", "alex", "villager", "cat")) {
            assertTrue(AudioAssets.PET_SFX[pet]!!.isNotEmpty())
        }
        assertEquals(
            AudioAssets.ALL_SFX.size,
            AudioAssets.ALL_SFX.toSet().size
        )
        assertTrue(AudioAssets.EMOTE in AudioAssets.ALL_SFX)
    }
}
