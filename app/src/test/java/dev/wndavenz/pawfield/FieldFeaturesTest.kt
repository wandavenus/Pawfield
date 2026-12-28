package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.hypot

class FieldFeaturesTest {

    @Test fun catalogHasSixFieldsDefaultRumput() {
        assertEquals(6, FieldCatalog.FIELDS.size)
        assertEquals("rumput", FieldCatalog.validateField(null))
        assertEquals("rumput", FieldCatalog.validateField("ngawur"))
        assertEquals("danau", FieldCatalog.validateField("danau"))
        assertTrue(FieldCatalog.builtinReflection("danau"))
        assertFalse(FieldCatalog.builtinReflection("pantai"))
        assertTrue(FieldCatalog.footprintsAllowed("salju"))
        assertFalse(FieldCatalog.footprintsAllowed("rumput"))
        assertFalse(FieldCatalog.cheerfulWeatherAllowed("tandus"))
        assertTrue(FieldCatalog.fieldSpeedK("tandus") < 1f)
    }

    @Test fun fxDefaultAllOffAndToggle() {
        val fx = FxSettings()
        assertEquals(0, fx.onCount)
        assertEquals(6, FxSettings.DEFS.size)
        val on = fx.with("rim", true)
        assertTrue(on.rim); assertEquals(1, on.onCount)
        assertEquals(6, FxSettings.all(true).onCount)
        assertEquals(fx, fx.with("ngawur", true))
    }

    @Test fun weatherAndTimeLockValidation() {
        assertEquals(null, WeatherLock.validate(null))
        assertEquals("rain", WeatherLock.validate("rain"))
        assertEquals(null, WeatherLock.validate("badai"))
        assertEquals(0f, TimeLock.validateHour(24f), 0.001f)
        assertEquals(23f, TimeLock.validateHour(-1f), 0.001f)
        assertEquals("18.18", TimeLock.clockLabel(18.3f))
        // Audit 1.16: bulat menit total, bkn potong per komponen.
        assertEquals("08.00", TimeLock.clockLabel(7.999f))
        assertEquals("00.00", TimeLock.clockLabel(23.999f))
        assertEquals(12f, TimeLock.validateHour(Float.POSITIVE_INFINITY), 0.001f)
        assertEquals(12f, TimeLock.validateHour(Float.NaN), 0.001f)
        assertEquals("senja keemasan", TimeLock.phaseLabel(18.3f))
    }

    @Test fun sleeperImmovableWalkerSlidesAround() {
        val sleeper = Physics.Body(100f, 200f, 30f, Physics.massFor("sleep", false))
        val walker = Physics.Body(140f, 200f, 30f, Physics.massFor("walk", false))
        val overlap = Physics.resolvePair(sleeper, walker)
        assertTrue(overlap > 0f)
        assertEquals(100f, sleeper.x, 0.001f)
        assertEquals(200f, sleeper.y, 0.001f)
        val dist = hypot(walker.x - sleeper.x, (walker.y - sleeper.y) / 0.45f)
        assertTrue(dist >= 59.9f)
    }

    @Test fun walkersPushEachOtherNoOverlap() {
        val a = Physics.Body(100f, 200f, 30f, 1f)
        val b = Physics.Body(130f, 200f, 30f, 1f)
        Physics.resolvePair(a, b)
        val dist = hypot(b.x - a.x, (b.y - a.y) / 0.45f)
        assertTrue(dist >= 59.9f)
        assertTrue(a.x < 100f && b.x > 130f)
    }

    @Test fun coincidentBodiesSeparateWithoutNaN() {
        val a = Physics.Body(100f, 200f, 30f, 1f)
        val b = Physics.Body(100f, 200f, 30f, 1f)
        Physics.resolvePair(a, b)
        assertFalse(a.x.isNaN()); assertFalse(b.x.isNaN())
        assertTrue(hypot(b.x - a.x, (b.y - a.y) / 0.45f) >= 59.9f)
    }

    @Test fun fenceSegmentBlocksButGatePasses() {
        // Pagar y=300, segmen kiri 0..150, gerbang 150..250.
        val atFence = Physics.Body(80f, 300f, 25f, 1f)
        assertTrue(Physics.resolveSegment(atFence, 0f, 300f, 150f, 300f, 5f) > 0f)
        assertTrue(kotlin.math.abs(atFence.y - 300f) > 5f)
        val atGate = Physics.Body(200f, 300f, 25f, 1f)
        assertEquals(0f, Physics.resolveSegment(atGate, 0f, 300f, 150f, 300f, 5f), 0.001f)
        assertEquals(0f, Physics.resolveSegment(atGate, 250f, 300f, 400f, 300f, 5f), 0.001f)
        assertEquals(200f, atGate.x, 0.001f)
    }

    @Test fun propCirclePushesOut() {
        val body = Physics.Body(110f, 200f, 25f, 1f)
        assertTrue(Physics.resolveCircle(body, 100f, 200f, 10f) > 0f)
        assertTrue(hypot(body.x - 100f, (body.y - 200f) / 0.45f) >= 34.9f)
    }

    @Test fun beachReflectionFadesInToDeepSea() {
        val shore = 270f; val h = 1000f
        assertEquals(0f, Physics.beachReflectionStrength(shore, shore, h), 0.001f)
        assertEquals(0f, Physics.beachReflectionStrength(shore + 50f, shore, h), 0.001f)
        val mid = Physics.beachReflectionStrength(shore - 37f, shore, h)
        assertTrue(mid in 0.4f..0.6f)
        assertEquals(1f, Physics.beachReflectionStrength(0f, shore, h), 0.001f)
    }

    @Test fun glitchOnlyAtPicnicEdges() {
        assertEquals(1f, Physics.glitchAmount(0f, 34f), 0.001f)
        assertEquals(0f, Physics.glitchAmount(17f, 34f), 0.001f)
        assertEquals(0.444f, Physics.glitchAmount(33.7f, 34f), 0.001f)
        assertEquals(0f, Physics.glitchAmount(1f, 0f), 0.001f)
    }

    @Test fun glitchCurveMatchesSpace() {
        // Masuk 0,95 dtk kuadrat: separuh jalan sisa 0,25.
        assertEquals(0.25f, Physics.glitchAmount(0.475f, 34f), 0.001f)
        assertEquals(0f, Physics.glitchAmount(0.95f, 34f), 0.001f)
        // Keluar 0,9 dtk kuadrat: 0,45 dtk sblm akhir sisa 0,25.
        assertEquals(0.25f, Physics.glitchAmount(33.55f, 34f), 0.001f)
        assertEquals(1f, Physics.glitchAmount(34f, 34f), 0.001f)
        // Di bawah ambang stabil 0,02 sblm jendela habis.
        assertTrue(Physics.glitchAmount(0.83f, 34f) < 0.02f)
    }
}
