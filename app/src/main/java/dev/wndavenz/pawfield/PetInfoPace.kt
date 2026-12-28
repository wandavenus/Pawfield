package dev.wndavenz.pawfield

import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sqrt

/**
 * Pace adaptif khusus screen info pet, meniru resep web Pitterpat
 * (benchmark 2026-12-28): situsnya mulus bkn krna WASM sakti, tp
 * render-nya diturunin sampe muat budget lalu di-upscale GPU.
 * Screen info lama render skala 320 (canvas 800x752, nyaris 1:1
 * pixel device) fine=0, raster ~30ms di Mi 9T, laju sprite cm
 * 27-31fps. Di sini render mulai skala 240 (canvas 600x564,
 * pixel 44% lbh dikit) fine tetep 0, trus skala ngikutin biaya
 * render terukur: lewat budget FPS pilihan -> turun bertahap,
 * longgar -> naik lg pelan, lantai 80% skala awal biar sprite
 * ga ancur. Ladang ga disentuh: adaptif di sana tetep mati atas
 * perintah pemilik, ini cm screen info.
 */
internal class PetInfoPace {

    /** Skala render aktif; 0 = blm diinisialisasi buat lebar ini. */
    var scale: Float = 0f
        private set

    private var emaMs = 0f
    private var samples = 0

    /** Reset pas hewan/screen berganti: mulai dr skala awal lg. */
    @Synchronized fun reset() {
        scale = 0f
        emaMs = 0f
        samples = 0
    }

    /**
     * Skala buat render berikutnya. [maxScale] = skala awal dr
     * lebar tujuan, dicap [MAX_SCALE]; layar kecil yg nominalnya
     * di bawah cap ga dipaksa naik.
     */
    @Synchronized fun currentScale(maxScale: Float): Float {
        val cap = min(MAX_SCALE, maxScale)
        if (scale <= 0f || scale > cap) scale = cap
        return scale
    }

    /**
     * Catat biaya satu render (raster + copy bitmap, di thread
     * latar) dan sesuaikan skala buat render berikutnya. Budget
     * = 92% interval FPS pilihan: render thread jalan paralel
     * UI, jd yg penting raster kelar sblm jadwal sprite berikut.
     * Penyesuaian cm tiap [SAMPLES_PER_STEP] render dan EMA
     * direset abis ganti skala, biar ga osilasi/bitmap resize
     * tiap frame.
     */
    @Synchronized fun onRender(durationMs: Float, fps: Int, maxScale: Float) {
        val cap = min(MAX_SCALE, maxScale)
        currentScale(cap)
        if (durationMs <= 0f) return
        emaMs = if (samples == 0) durationMs
            else emaMs + EMA_ALPHA * (durationMs - emaMs)
        samples++
        if (samples < SAMPLES_PER_STEP) return
        val budgetMs = 1000f / FpsSetting.validate(fps) * BUDGET_FRACTION
        // Cap kecil (jendela sempit) lantainya ikut cap, bkn
        // MIN_SCALE: coerceIn(floor,cap) range kosong = throw
        // di thread render (audit 1.16).
        val floor = min(cap, max(MIN_SCALE, quantize(cap * FLOOR_FRACTION)))
        // Biaya raster ~ skala^2, jd skala tujuan dr rasio budget.
        val desired = scale * sqrt(budgetMs / emaMs)
        val next = when {
            desired <= scale - STEP ->
                quantize(max(desired, scale - MAX_DROP)).coerceIn(floor, cap)
            desired >= scale + STEP ->
                quantize(min(desired, scale + STEP)).coerceIn(floor, cap)
            else -> scale
        }
        if (next != scale) {
            scale = next
            emaMs = 0f
            samples = 0
        } else {
            // Tetep di skala ini; EMA lanjut tp jendela keputusan
            // berikutnya mulai dr nol biar ga mutusin tiap frame.
            samples = 0
        }
    }

    companion object {
        /** Skala awal/cap: canvas 600x564, upscale ~1,4x ke tujuan. */
        const val MAX_SCALE = 240f
        /** Lantai absolut; di Mi 9T lantainya 192 (80% dr 240). */
        const val MIN_SCALE = 144f
        const val FLOOR_FRACTION = 0.8f
        const val STEP = 6f
        const val MAX_DROP = 18f
        const val SAMPLES_PER_STEP = 4
        const val EMA_ALPHA = 0.3f
        const val BUDGET_FRACTION = 0.92f

        internal fun quantize(scale: Float): Float =
            (scale / STEP).roundToInt() * STEP
    }
}
