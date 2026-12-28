package dev.wndavenz.pawfield

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs

class FocusCameraTest {

    @Test
    fun targetZoomHewanDepanGedeZoomDikit() {
        // Hewan depan selebar 188dp di layar 392dp: target 62%
        // lebar layar = 243dp, zoom pas ~1.29 -> diklem MIN.
        assertEquals(
            FocusCamera.MIN_ZOOM,
            FocusCamera.targetZoom(188f, 392f), 0.001f
        )
    }

    @Test
    fun targetZoomHewanKecilZoomDalemDiklemMax() {
        // Cat jauh selebar 45dp: exact 5.4x -> diklem MAX.
        assertEquals(
            FocusCamera.MAX_ZOOM,
            FocusCamera.targetZoom(45f, 392f), 0.001f
        )
    }

    @Test
    fun targetZoomTengahPasFraksiLayar() {
        // Lebar 128dp -> zoom 1.9, hasil tampil 243dp = 62% dr 392.
        val zoom = FocusCamera.targetZoom(128f, 392f)
        assertEquals(0.62f * 392f, 128f * zoom, 0.5f)
    }

    @Test
    fun clampCenterViewportGaKeluarLadang() {
        val c = FocusCamera.clampCenter(0f, 0f, 392f, 850f, 2f)
        assertEquals(98f, c[0], 0.001f)
        assertEquals(212.5f, c[1], 0.001f)
        val c2 = FocusCamera.clampCenter(9999f, 9999f, 392f, 850f, 2f)
        assertEquals(294f, c2[0], 0.001f)
        assertEquals(637.5f, c2[1], 0.001f)
    }

    @Test
    fun clampCenterZoomSatuPusatLayar() {
        val c = FocusCamera.clampCenter(10f, 20f, 392f, 850f, 1f)
        assertEquals(196f, c[0], 0.001f)
        assertEquals(425f, c[1], 0.001f)
    }

    @Test
    fun smoothMendekatiTanpaOvershoot() {
        var v = 1f
        repeat(240) { v = FocusCamera.smooth(v, 2.1f, 1f / 60f, 3.2f) }
        assertTrue(abs(v - 2.1f) < 0.01f)
        assertTrue(v <= 2.1f)
    }

    @Test
    fun smoothFrameRateIndependent() {
        var a = 0f
        repeat(60) { a = FocusCamera.smooth(a, 100f, 1f / 60f, 4f) }
        var b = 0f
        repeat(30) { b = FocusCamera.smooth(b, 100f, 1f / 30f, 4f) }
        assertEquals(a, b, 0.01f)
    }

    @Test
    fun screenWorldBolakBalikSama() {
        val w = FocusCamera.screenToWorld(300f, 600f, 150f, 400f, 392f, 850f, 2.1f)
        val s = FocusCamera.worldToScreen(w[0], w[1], 150f, 400f, 392f, 850f, 2.1f)
        assertEquals(300f, s[0], 0.01f)
        assertEquals(600f, s[1], 0.01f)
    }

    @Test
    fun hewanTerfokusTetepDiFramePasDiTepi() {
        // Hewan di pojok kiri atas dunia: pusat diklem, hewan
        // tampil di dlm layar, ga keluar frame.
        val zoom = 2.1f
        val c = FocusCamera.clampCenter(24f, 60f, 392f, 850f, zoom)
        val s = FocusCamera.worldToScreen(24f, 60f, c[0], c[1], 392f, 850f, zoom)
        assertTrue(s[0] in 0f..392f)
        assertTrue(s[1] in 0f..850f)
    }
}

class HoldToFocusTest {

    @Test
    fun zoomTahanNaikPelanSebagianJalan() {
        assertEquals(1f, FocusCamera.holdZoom(2.1f, 0f), 0.001f)
        val mid = FocusCamera.holdZoom(2.1f, 0.5f)
        assertTrue(mid > 1f && mid < 1.3f)
        // Di 1 detik fase tahan cm sebagian perjalanan, sisanya
        // zoom cepet sesudah commit.
        assertEquals(
            1f + 1.1f * FocusCamera.HOLD_ZOOM_FRACTION,
            FocusCamera.holdZoom(2.1f, 1f), 0.001f
        )
        // Tahan lbh lama dr 1 detik ga nambah zoom fase tahan.
        assertEquals(
            FocusCamera.holdZoom(2.1f, 1f),
            FocusCamera.holdZoom(2.1f, 2f), 0.001f
        )
    }

    @Test
    fun commitPasSatuDetik() {
        assertEquals(1f, FocusCamera.HOLD_SECONDS, 0.001f)
        assertFalse(FocusCamera.holdCommitted(0.99f))
        assertTrue(FocusCamera.holdCommitted(1f))
        assertTrue(FocusCamera.holdCommitted(2f))
    }

    @Test
    fun lepasSingkatTrickTengahBatal() {
        assertEquals(
            FocusCamera.ReleaseAction.TRICK,
            FocusCamera.releaseAction(0.15f)
        )
        assertEquals(
            FocusCamera.ReleaseAction.TRICK,
            FocusCamera.releaseAction(FocusCamera.TAP_SECONDS)
        )
        assertEquals(
            FocusCamera.ReleaseAction.CANCEL,
            FocusCamera.releaseAction(0.7f)
        )
        assertEquals(
            FocusCamera.ReleaseAction.COMMITTED,
            FocusCamera.releaseAction(1f)
        )
        assertEquals(
            FocusCamera.ReleaseAction.COMMITTED,
            FocusCamera.releaseAction(1.1f)
        )
    }
}

class PetGestureTest {

    @Test
    fun dragHorizontalMuterYawSebanding() {
        val yaw = PetGesture.yawAfterDrag(0f, 100f)
        assertEquals(100f * PetGesture.YAW_PER_DP, yaw, 0.001f)
        // Geser balik arah sebaliknya, yaw balik.
        assertEquals(0f, PetGesture.yawAfterDrag(yaw, -100f), 0.001f)
    }

    @Test
    fun ketukPendekDiamItuTap() {
        assertTrue(PetGesture.isTap(3f, -4f, 120L))
        assertTrue(PetGesture.isTap(0f, 0f, PetGesture.TAP_MAX_MS))
    }

    @Test
    fun geserJauhAtauLamaBukanTap() {
        assertFalse(PetGesture.isTap(60f, 0f, 120L))
        assertFalse(PetGesture.isTap(0f, 0f, PetGesture.TAP_MAX_MS + 1))
    }

    @Test
    fun inersiaMeluruhSampeBerhenti() {
        var v = 4f
        repeat(600) { v = PetGesture.decayYawVelocity(v, 1f / 60f) }
        assertEquals(0f, v, 0.001f)
    }
}

class PetDialogVisibilityTest {

    @Test
    fun dialogTampilPasFokusDiLadang() {
        assertTrue(PetDialogVisibility.shouldShow(true, false))
    }

    @Test
    fun dialogSembunyiPasScreenInfoKebuka() {
        // Bug 1.6: dialog ngambang di atas screen info pet.
        assertFalse(PetDialogVisibility.shouldShow(true, true))
    }

    @Test
    fun dialogSembunyiPasPanelPengaturanKebuka() {
        assertFalse(PetDialogVisibility.shouldShow(true, false, true))
        assertFalse(PetDialogVisibility.shouldShow(true, true, true))
    }

    @Test
    fun dialogCmTampilFokusPanelNutupInfoNutup() {
        // Pin state penuh: satu-satunya kombinasi tampil
        // fokus + panel nutup + info nutup.
        for (focus in listOf(false, true)) {
            for (info in listOf(false, true)) {
                for (panel in listOf(false, true)) {
                    assertEquals(
                        focus && !info && !panel,
                        PetDialogVisibility.shouldShow(focus, info, panel)
                    )
                }
            }
        }
    }

    @Test
    fun dialogSembunyiTanpaFokus() {
        assertFalse(PetDialogVisibility.shouldShow(false, false))
        assertFalse(PetDialogVisibility.shouldShow(false, true))
    }
}

class SettingsPanelVisibilityTest {

    @Test
    fun scrimTampilPasPanelKebukaDiLadang() {
        // Pencet di mana aja di luar panel kena scrim -> nutup.
        assertTrue(SettingsPanelVisibility.shouldShowScrim(true, false))
    }

    @Test
    fun scrimSembunyiPasPanelKetutup() {
        // Panel ketutup: ladang terima sentuhan normal lg
        // (ketuk trick, teken lama zoom, keluar zoom).
        assertFalse(SettingsPanelVisibility.shouldShowScrim(false, false))
    }

    @Test
    fun scrimSembunyiPasScreenInfoKebuka() {
        // Masuk screen info pet nutup panel; scrim ga boleh
        // nongol di atas screen info atw pas balik ke ladang.
        assertFalse(SettingsPanelVisibility.shouldShowScrim(true, true))
        assertFalse(SettingsPanelVisibility.shouldShowScrim(false, true))
    }
}

class FloatingButtonsVisibilityTest {

    @Test
    fun tombolTampilDiLadangBersih() {
        assertTrue(FloatingButtonsVisibility.shouldShow(false, false, false))
    }

    @Test
    fun tombolSembunyiPasPanelDialogAtwInfoKebuka() {
        // Screenshot 1.14: gear + bunga nongol di atas panel.
        assertFalse(FloatingButtonsVisibility.shouldShow(true, false, false))
        assertFalse(FloatingButtonsVisibility.shouldShow(false, true, false))
        assertFalse(FloatingButtonsVisibility.shouldShow(false, false, true))
        assertFalse(FloatingButtonsVisibility.shouldShow(true, true, true))
    }

    @Test
    fun dialogPetSembunyiPasPanelKebuka() {
        // Panel 74% tinggi layar + dialog bawah bs tabrakan
        // visual, terutama landscape.
        assertFalse(PetDialogVisibility.shouldShow(true, false, true))
        assertTrue(PetDialogVisibility.shouldShow(true, false, false))
    }
}

class BackNavigationTest {

    @Test
    fun urutanBackPersisPerilakuLama() {
        // Screen info menang atas semuanya.
        assertEquals(
            BackNavigation.Action.CLOSE_INFO,
            BackNavigation.decide(true, true, true, true)
        )
        // Subhalaman settings balik ke daftar judul dl.
        assertEquals(
            BackNavigation.Action.SETTINGS_PAGE_BACK,
            BackNavigation.decide(false, true, true, true)
        )
        // Panel di daftar judul: nutup panel, bkn keluar zoom.
        assertEquals(
            BackNavigation.Action.CLOSE_SETTINGS,
            BackNavigation.decide(false, true, false, true)
        )
        // Ladang fokus zoom: keluar zoom dl.
        assertEquals(
            BackNavigation.Action.CLEAR_FOCUS,
            BackNavigation.decide(false, false, false, true)
        )
        // Ladang bersih: keluar app.
        assertEquals(
            BackNavigation.Action.EXIT,
            BackNavigation.decide(false, false, false, false)
        )
        // Subpage tanpa panel (state ga mungkin) ga nyangkut:
        // jatuh ke fokus/exit, bkn settings.
        assertEquals(
            BackNavigation.Action.CLEAR_FOCUS,
            BackNavigation.decide(false, false, true, true)
        )
        assertEquals(
            BackNavigation.Action.EXIT,
            BackNavigation.decide(false, false, true, false)
        )
    }
}
