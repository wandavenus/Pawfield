package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class EventCatalogTest {

    @Test fun nineEventsRegisteredOnce() {
        assertEquals(9, EventCatalog.DURATIONS.size)
        assertEquals(9, EventCatalog.TYPES.size)
        assertEquals(
            EventCatalog.DURATIONS.keys,
            EventCatalog.TYPES.map { it.first }.toSet()
        )
        assertEquals(9, EventCatalog.TYPES.map { it.second }.toSet().size)
    }

    @Test fun oldDurationsUnchangedMiniInRange() {
        assertEquals(34f, EventCatalog.DURATIONS["picnic"])
        assertEquals(28f, EventCatalog.DURATIONS["parade"])
        assertEquals(20f, EventCatalog.DURATIONS["chase"])
        assertEquals(26f, EventCatalog.DURATIONS["nap"])
        assertEquals(18f, EventCatalog.DURATIONS["race"])
        for (type in EventCatalog.MINI) {
            val dur = EventCatalog.DURATIONS[type]!!
            assertTrue("$type dur $dur", dur in 10f..16f)
        }
        assertEquals(
            setOf("chat", "joke", "greet", "story"),
            EventCatalog.MINI
        )
    }

    @Test fun delayAlways15To30() {
        assertEquals(15f, EventCatalog.delaySeconds(0f), 0.001f)
        assertEquals(30f, EventCatalog.delaySeconds(1f), 0.001f)
        assertEquals(22.5f, EventCatalog.delaySeconds(0.5f), 0.001f)
        // Di luar [0,1] tetep diklem ke rentang.
        assertEquals(15f, EventCatalog.delaySeconds(-1f), 0.001f)
        assertEquals(30f, EventCatalog.delaySeconds(2f), 0.001f)
        var r = 0f
        while (r < 1f) {
            assertTrue(EventCatalog.delaySeconds(r) in 15f..30f)
            r += 0.01f
        }
    }

    @Test fun miniParticipants() {
        assertEquals(2, EventCatalog.participants("chat"))
        assertEquals(2, EventCatalog.participants("greet"))
        assertEquals(3, EventCatalog.participants("joke"))
        assertEquals(3, EventCatalog.participants("story"))
        assertEquals(5, EventCatalog.participants("picnic"))
    }
}
