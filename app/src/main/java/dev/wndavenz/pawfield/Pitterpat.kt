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

    /** Render satu sprite ke [out]; balik width shl 16 or height, 0 klo gagal. */
    external fun render(
        idx: Int, scale: Float, mode: Int, t: Float, yaw: Float,
        sit: Float, lean: Float, headYaw: Float, headPitch: Float,
        eyeOpen: Float, aux: Float, dt: Float, out: ByteBuffer
    ): Int

    /** Durasi trick upstream (detik); -1 = nap open-ended. */
    external fun moveSeconds(idx: Int, mode: Int): Float

    /** Drift maju trick yg lagi jalan, unit model/detik. */
    external fun drift(idx: Int): Float
}
