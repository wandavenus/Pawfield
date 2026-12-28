package dev.wndavenz.pawfield

import java.nio.ByteBuffer

/**
 * JNI bridge ke mesin asli Pitterpat (crates/core, RephlexZero,
 * GNU GPL v3) yang dicompile native arm64. Wrapper-nya setara
 * wrapper WASM di Space Ladang Hewan: pose/trick/render sprite
 * jadi pixel RGBA di direct buffer.
 */
object Pitterpat {
    init {
        System.loadLibrary("pawfield")
    }

    external fun init(): Int

    /**
     * Render satu sprite ke [out]; balik width shl 16 or height,
     * 0 klo gagal. [fine] 1 = supersampling 2x mesin (sprite
     * kecil ladang), 0 = tanpa supersampling (sprite gede screen
     * info: skala 320 + fine = 2,4 jt sampel SDF, raster ~65ms
     * di Mi 9T, sprite cm update ~15fps walopun UI mulus; AA tepi
     * mesin analitik dr jarak kontur, jd fine=0 di skala gede
     * kualitasnya kejaga, sampelnya 4x lbh dikit).
     */
    external fun render(
        idx: Int, scale: Float, fine: Int, mode: Int, t: Float, yaw: Float,
        sit: Float, lean: Float, headYaw: Float, headPitch: Float,
        eyeOpen: Float, aux: Float, dt: Float, out: ByteBuffer
    ): Int

    /** Durasi trick upstream (detik); -1 = nap open-ended. */
    external fun moveSeconds(idx: Int, mode: Int): Float

    /** Drift maju trick yg lagi jalan, unit model/detik. */
    external fun drift(idx: Int): Float
}
