package dev.wndavenz.pawfield

import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sqrt

/**
 * Pace adaptif ladang + zoom fokus, resep web Pitterpat yg sama
 * kek screen info (perintah pemilik 2026-12-28: pace diterapin
 * di luar screen info jg). Mulai kualitas penuh persis tuning
 * lama: fine supersampling nyala, sharp 1,0. Biaya batch render
 * 5 hewan diukur di thread latar; lewat budget FPS pilihan ->
 * fine dimatiin dl (urutan web pace), masi lewat -> sharp
 * (pengali skala render semua hewan) turun bertahap sampe
 * lantai [MIN_SHARP], hasilnya di-upscale GPU. Longgar -> sharp
 * naik lg pelan, fine nyala lg cm klo biaya fine=0 cukup kecil
 * sampe biaya fine=1 (~4x sampel) diprediksi tetep muat budget.
 * Subjek zoom fokus yg render skala 320 fine=1 (~65ms) paling
 * kebantu: batch semahal itu langsung kena langkah cepat tanpa
 * nunggu EMA. Jadwal FPS setting 30/45/60 tetep targetnya.
 */
internal class FieldPace {

    /** Supersampling mesin masi nyala? */
    @Volatile var fine: Boolean = true
        private set

    /** Pengali skala render semua hewan, 0,65..1,0. */
    @Volatile var sharp: Float = 1f
        private set

    private var emaMs = 0f
    private var samples = 0

    /**
     * Catat biaya satu batch render (5 hewan, raster + copy)
     * dan sesuaikan fine/sharp buat batch berikutnya.
     */
    @Synchronized
    fun onBatch(durationMs: Float, fps: Int) {
        if (durationMs <= 0f) return
        val budgetMs = 1000f / FpsSetting.validate(fps) * BUDGET_FRACTION
        // Batch jauh lewat budget (subjek zoom skala gede):
        // langsung fine mati + sharp turun, jangan nunggu EMA
        // sambil sprite update belasan fps.
        if (durationMs > budgetMs * FAST_PATH_RATIO) {
            fine = false
            val target = sqrt(budgetMs / durationMs)
            sharp = max(
                MIN_SHARP,
                quantizeSharp(min(sharp, max(target, sharp * MAX_FAST_DROP)))
            )
            emaMs = 0f
            samples = 0
            return
        }
        emaMs = if (samples == 0) durationMs
            else emaMs + EMA_ALPHA * (durationMs - emaMs)
        samples++
        if (samples < SAMPLES_PER_STEP) return
        samples = 0
        when {
            emaMs > budgetMs && fine -> {
                // Urutan web pace: fine mati dl, sharp belakangan.
                fine = false
                emaMs = 0f
            }
            emaMs > budgetMs && sharp > MIN_SHARP -> {
                val target = sharp * sqrt(budgetMs / emaMs)
                sharp = max(
                    MIN_SHARP,
                    quantizeSharp(max(target, sharp - MAX_STEP_DROP))
                )
                emaMs = 0f
            }
            emaMs < budgetMs * RECOVER_FRACTION && sharp < 1f -> {
                sharp = quantizeSharp(min(1f, sharp + RECOVER_STEP))
                emaMs = 0f
            }
            emaMs < budgetMs * FINE_RESTORE_FRACTION && !fine && sharp >= 1f -> {
                fine = true
                emaMs = 0f
            }
        }
    }

    companion object {
        const val MIN_SHARP = 0.65f
        const val BUDGET_FRACTION = 0.92f
        const val FAST_PATH_RATIO = 2f
        const val MAX_FAST_DROP = 0.7f
        const val MAX_STEP_DROP = 0.12f
        const val RECOVER_STEP = 0.04f
        const val RECOVER_FRACTION = 0.6f
        const val FINE_RESTORE_FRACTION = 0.22f
        const val SAMPLES_PER_STEP = 4
        const val EMA_ALPHA = 0.3f

        internal fun quantizeSharp(sharp: Float): Float =
            (sharp * 50f).roundToInt() / 50f
    }
}
