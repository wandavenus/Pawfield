package dev.wndavenz.pawfield

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import android.os.Handler
import android.os.HandlerThread
import android.view.Choreographer
import android.view.MotionEvent
import android.view.View
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.random.Random

/**
 * Screen info pet (permintaan pemilik 2026-12-28): sprite gede
 * di tengah layar, diam di tempat ga jalan ke mana-mana.
 * Geser sprite = muter ngikutin arah jari (yaw model), ketuk
 * doang = emote/trick asli upstream hewan itu. Sprite tampil
 * 92% lebar layar (digedein dr 78% atas perintah pemilik);
 * skala render-nya diatur pace adaptif, bkn ukuran tampil,
 * jd laju sprite tetep kejaga. Latar pastel
 * nyambung ladang, shadow lembut di bawah sprite, tanpa toast.
 * Laju render ngikutin setting FPS yg sama (30/45/60).
 */
class PetInfoView(context: Context) : View(context), Choreographer.FrameCallback {

    private val density = resources.displayMetrics.density
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val spritePaint = Paint(Paint.FILTER_BITMAP_FLAG)
    private val rnd = Random.Default

    /** Penyedia FPS aktif dr setting; MainActivity yg nyambungin. */
    var fpsProvider: () -> Int = { FpsSetting.DEFAULT }

    /** Ketuk jd emote: activity mainin jingle marimba. */
    var onEmote: (() -> Unit)? = null

    private var info: FieldView.PetInfo? = null

    // Yaw model: -PI/2 = ngadep kamera (konvensi mesin sama kek
    // heading ladang atan2(-hy, hx), hy positif = ke penonton).
    private var yaw = (-PI / 2).toFloat()
    private var yawVelocity = 0f
    private var dragging = false

    private var trickMode = 0
    private var trickMove = -1
    private var trickT = 0f
    private var trickDur = 0f
    private var trickChain = 0
    private var lastMove = -1

    // Sprite dirender di thread latar (benchmark 2026-12-28:
    // render mesin sprite gede di UI thread bikin screen info
    // median frame 65ms, 100% janky, Slow UI thread semua --
    // akar yg sama kek ladang 1.5). Snapshot pose di UI thread,
    // raster di latar, bitmap yg tampil dipublish volatile dr
    // slot triple-buffer biar HWUI ga baca yg lg dimutasi.
    @Volatile private var sprite: Bitmap? = null
    private val spriteSlots = arrayOfNulls<Bitmap>(3)
    private var spriteSlot = 0
    // Lazy: 3,2 MB direct buffer cm dialokasi pas info pet
    // pertama dibuka, bkn tiap onCreate.
    private val buffer: ByteBuffer by lazy {
        ByteBuffer.allocateDirect(900 * 900 * 4).order(ByteOrder.nativeOrder())
    }
    private val destRect = RectF()
    private var renderThread: HandlerThread? = null
    private var renderHandler: Handler? = null
    @Volatile private var renderBusy = false
    @Volatile private var renderGeneration = 0
    private var pendingDt = 0f
    private var bgBitmap: Bitmap? = null

    // Pace adaptif screen info (resep web Pitterpat): skala
    // render ngikutin biaya raster terukur, upscale GPU ke
    // ukuran tampil. Ladang ga ikut adaptif.
    private val pace = PetInfoPace()

    private var running = false
    private var lastNanos = 0L
    private var elapsed = 0f
    private var renderAccum = 1f
    private var blinkAt = 2f
    private var blinkT = 0f

    init {
        // Opt-out Force Dark, sama kek ladang: inversi mode
        // malam sistem/MIUI ga boleh ngutak-atik warna pastel.
        if (android.os.Build.VERSION.SDK_INT >= 29) isForceDarkAllowed = false
        Pitterpat.init()
    }

    /** Tunjukin hewan ini; yaw balik ngadep kamera, trick bersih. */
    fun show(pet: FieldView.PetInfo) {
        info = pet
        contentDescription =
            "Sprite ${pet.displayName}. Geser buat muter, ketuk buat emote."
        isFocusable = true
        // Sprite hewan sebelumnya jangan sempet tampil; render
        // latar yg lg jalan buat hewan lama jg ga boleh publish.
        renderGeneration++
        sprite = null
        pendingDt = 0f
        pace.reset()
        yaw = (-PI / 2).toFloat()
        yawVelocity = 0f
        trickMode = 0
        trickMove = -1
        lastMove = -1
        renderAccum = 1f
        invalidate()
    }

    fun start() {
        if (running) return
        running = true
        lastNanos = 0L
        Choreographer.getInstance().postFrameCallback(this)
    }

    fun stop() {
        running = false
        Choreographer.getInstance().removeFrameCallback(this)
    }

    override fun onDetachedFromWindow() {
        stop()
        bgBitmap?.recycle()
        bgBitmap = null
        renderThread?.quitSafely()
        renderThread = null
        renderHandler = null
        super.onDetachedFromWindow()
    }

    private fun ensureRenderHandler(): Handler {
        renderHandler?.let { return it }
        val thread = HandlerThread("pawfield-info-render")
        thread.start()
        renderThread = thread
        return Handler(thread.looper).also { renderHandler = it }
    }

    // ---------- emote (trick asli upstream) ----------
    private fun startTrick(moveIdx: Int) {
        val pet = info ?: return
        val mode = if (moveIdx >= 8) FieldView.MODE_HIDE
            else FieldView.MODE_TRICK + moveIdx
        val secs = Pitterpat.moveSeconds(pet.idx, mode)
        lastMove = moveIdx
        trickMove = moveIdx
        trickMode = mode
        trickT = 0f
        trickDur = when {
            secs < 0 -> 6f + rnd.nextFloat() * 3f
            secs == 0f -> 3f
            else -> secs
        }
        trickChain = when {
            secs < 0 -> FieldView.MODE_WAKE
            moveIdx >= 8 -> FieldView.MODE_EMERGE
            else -> 0
        }
    }

    private fun randomTrick() {
        if (trickMode != 0) return
        var move: Int
        do { move = rnd.nextInt(9) } while (move == lastMove)
        startTrick(move)
    }

    private fun updateTrick(dt: Float) {
        if (trickMode == 0) return
        trickT += dt
        if (trickT < trickDur) return
        val pet = info
        val chain = trickChain
        trickMode = 0
        trickMove = -1
        trickChain = 0
        if (chain != 0 && pet != null) {
            val secs = Pitterpat.moveSeconds(pet.idx, chain)
            trickMode = chain
            trickT = 0f
            trickDur = max(0.8f, if (secs == 0f) 1.2f else secs)
        }
    }

    // ---------- gestur: geser muter, ketuk emote ----------
    private var activePointerId = MotionEvent.INVALID_POINTER_ID
    private var downX = 0f
    private var downY = 0f
    private var downAtMs = 0L
    private var lastDragX = 0f
    private var lastDragAtMs = 0L

    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                activePointerId = event.getPointerId(0)
                downX = event.x / density
                downY = event.y / density
                downAtMs = event.eventTime
                lastDragX = downX
                lastDragAtMs = event.eventTime
                dragging = true
                yawVelocity = 0f
                return true
            }
            MotionEvent.ACTION_MOVE -> {
                if (!dragging) return true
                val idx = event.findPointerIndex(activePointerId)
                if (idx < 0) return true
                val x = event.getX(idx) / density
                val dx = x - lastDragX
                yaw = PetGesture.yawAfterDrag(yaw, dx)
                val dtMs = max(8L, event.eventTime - lastDragAtMs)
                // Kecepatan inersia dihalusin: jitter 1 ms ga
                // langsung jd fling maks (audit 1.16).
                val inst = dx * PetGesture.YAW_PER_DP * 1000f / dtMs
                yawVelocity = yawVelocity * 0.6f + inst * 0.4f
                lastDragX = x
                lastDragAtMs = event.eventTime
                renderAccum = 1f // muter hrs responsif ngikutin jari
                return true
            }
            MotionEvent.ACTION_POINTER_UP -> {
                // Jari aktif lepas tp jari lain masi nempel:
                // serah terima tanpa lompatan posisi.
                if (event.getPointerId(event.actionIndex) == activePointerId) {
                    val next = if (event.actionIndex == 0) 1 else 0
                    if (next < event.pointerCount) {
                        activePointerId = event.getPointerId(next)
                        lastDragX = event.getX(next) / density
                        lastDragAtMs = event.eventTime
                        yawVelocity = 0f
                    }
                }
                return true
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                val wasDragging = dragging
                dragging = false
                activePointerId = MotionEvent.INVALID_POINTER_ID
                if (event.actionMasked == MotionEvent.ACTION_CANCEL) {
                    yawVelocity = 0f
                } else if (wasDragging) {
                    val dx = event.x / density - downX
                    val dy = event.y / density - downY
                    if (PetGesture.isTap(dx, dy, event.eventTime - downAtMs)) {
                        yawVelocity = 0f
                        performClick()
                        if (trickMode == 0) onEmote?.invoke()
                        randomTrick()
                        renderAccum = 1f
                    } else if (event.eventTime - lastDragAtMs > 80L) {
                        // Drag berhenti dl baru lepas: ga ada fling basi.
                        yawVelocity = 0f
                    } else {
                        yawVelocity = yawVelocity.coerceIn(-6f, 6f)
                    }
                }
                return true
            }
        }
        return super.onTouchEvent(event)
    }

    override fun performClick(): Boolean {
        super.performClick()
        return true
    }

    // ---------- loop render ----------
    override fun doFrame(frameTimeNanos: Long) {
        if (!running) return
        Choreographer.getInstance().postFrameCallback(this)
        if (lastNanos == 0L) {
            lastNanos = frameTimeNanos
            return
        }
        val dt = min((frameTimeNanos - lastNanos) / 1e9f, 0.25f)
        lastNanos = frameTimeNanos
        elapsed += dt
        updateTrick(dt)
        if (!dragging && yawVelocity != 0f) {
            yaw += yawVelocity * dt
            yawVelocity = PetGesture.decayYawVelocity(yawVelocity, dt)
            renderAccum = 1f
        }
        renderAccum += dt
        pendingDt = min(pendingDt + dt, 0.12f)
        val interval = FpsSetting.intervalSeconds(fpsProvider())
        if (renderAccum >= interval && !renderBusy) {
            renderAccum = min(renderAccum - interval, interval)
            val stepDt = pendingDt
            pendingDt = 0f
            requestRender(stepDt)
        }
    }

    /** Snapshot pose di UI thread, raster-nya di thread latar. */
    private fun requestRender(stepDt: Float) {
        val pet = info ?: return
        if (width <= 0) return
        val wDp = width / density
        // Sprite gede: lebar tujuan ~78% layar. Render-nya
        // pace adaptif kek web: mulai skala 240 (canvas
        // 600x564) fine=0, upscale GPU ke tujuan, skala
        // turun/naik ngikutin biaya render vs budget FPS.
        // Skala 320 lama (~1:1) raster-nya ~30ms di Mi 9T,
        // laju sprite cm 27-31fps.
        val destWidthPx = wDp * SPRITE_WIDTH_FRACTION * density
        val nominalScale = spriteRenderScale(destWidthPx, 320f)
        val maxScale = min(PetInfoPace.MAX_SCALE, nominalScale)
        val scale = pace.currentScale(maxScale)
        val fps = fpsProvider()
        blinkAt -= stepDt
        if (blinkAt <= 0) {
            blinkT = 0.13f
            blinkAt = 2.3f + rnd.nextFloat() * 2.4f
        }
        if (blinkT > 0) blinkT -= stepDt
        val eye = if (blinkT > 0) 0.05f else 1f
        val idx = pet.idx
        val mode = trickMode
        val t = elapsed
        val yawSnap = yaw
        val generation = renderGeneration
        renderBusy = true
        ensureRenderHandler().post {
          try {
            val renderStartNs = System.nanoTime()
            buffer.clear()
            // fine=0: tanpa supersampling 2x, AA tepi analitik
            // dr jarak kontur, jd upscale tetep mulus.
            // Native stage bersama ladang: render diserialisasi
            // biar memcpy shim ga balapan realloc render sebelah
            // pas transisi buka/tutup info (audit 1.16).
            val packed = synchronized(Pitterpat) {
                Pitterpat.render(
                    idx, scale, 0, mode, t, yawSnap,
                    0f, 0f, 0f, 0f, eye, 0f, stepDt, buffer
                )
            }
            if (packed != 0 && generation == renderGeneration) {
                val w = packed shr 16
                val h = packed and 0xFFFF
                spriteSlot = (spriteSlot + 1) % spriteSlots.size
                var bmp = spriteSlots[spriteSlot]
                if (bmp == null || bmp.width != w || bmp.height != h) {
                    bmp = if (bmp != null && bmp.isMutable &&
                        bmp.allocationByteCount >= w * h * 4
                    ) {
                        bmp.reconfigure(w, h, Bitmap.Config.ARGB_8888)
                        bmp
                    } else {
                        Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
                    }
                    spriteSlots[spriteSlot] = bmp
                }
                buffer.position(0)
                bmp.copyPixelsFromBuffer(buffer)
                bmp.prepareToDraw()
                sprite = bmp
                postInvalidate()
            }
            // Biaya render penuh (raster + copy) buat pace:
            // skala berikutnya turun klo lewat budget FPS,
            // naik lg klo longgar, lantai 80% skala awal.
            val renderMs = (System.nanoTime() - renderStartNs) / 1e6f
            pace.onRender(renderMs, fps, maxScale)
          } finally {
            // Exception apa pun ga boleh nyangkut renderBusy:
            // sprite beku selamanya klo ga di-reset.
            renderBusy = false
          }
        }
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        if (width <= 0 || height <= 0) return
        // Latar statis (gradasi, halo, petak, shadow, bunga)
        // di-pre-render sekali jd bitmap: onDraw tinggal blit +
        // gambar sprite, ga bikin shader/parse warna tiap frame.
        var bg = bgBitmap
        if (bg == null || bg.width != width || bg.height != height) {
            val old = bg
            bg = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
            if (old != null && old !== bg) old.recycle()
            val bgCanvas = Canvas(bg)
            bgCanvas.scale(density, density)
            drawBackground(bgCanvas, width / density, height / density)
            bg.prepareToDraw()
            bgBitmap = bg
        }
        canvas.drawBitmap(bg, 0f, 0f, null)
        val w = width / density
        val h = height / density
        canvas.save()
        canvas.scale(density, density)
        val cx = w / 2f
        val groundY = h * GROUND_FRACTION
        val spriteW = spriteWidthDp(w, h)
        val spriteH = spriteW * 2.35f / 2.5f
        // Sprite gede di tengah, kaki di groundY.
        sprite?.let { bmp ->
            val left = cx - spriteW / 2f
            val top = groundY - spriteH * 0.74f
            destRect.set(left, top, left + spriteW, top + spriteH)
            canvas.drawBitmap(bmp, null, destRect, spritePaint)
        }
        canvas.restore()
    }

    private fun drawBackground(canvas: Canvas, w: Float, h: Float) {
        // Latar pastel nyambung ladang: gradasi rumput lembut
        // + petak cahaya bulat di belakang sprite.
        paint.shader = LinearGradient(
            0f, 0f, 0f, h,
            intArrayOf(
                Color.parseColor("#eaf7dc"), Color.parseColor("#cdeec4"),
                Color.parseColor("#a8dcb0"), Color.parseColor("#8fce9c")
            ),
            floatArrayOf(0f, 0.4f, 0.78f, 1f), Shader.TileMode.CLAMP
        )
        canvas.drawRect(0f, 0f, w, h, paint)
        paint.shader = null

        val cx = w / 2f
        val groundY = h * GROUND_FRACTION
        val spriteW = spriteWidthDp(w, h)
        val spriteH = spriteW * 2.35f / 2.5f

        // Halo cahaya lembut di belakang sprite.
        paint.shader = RadialGradient(
            cx, groundY - spriteH * 0.42f, spriteW * 0.62f,
            Color.argb(90, 255, 252, 235), Color.argb(0, 255, 252, 235),
            Shader.TileMode.CLAMP
        )
        canvas.drawCircle(cx, groundY - spriteH * 0.42f, spriteW * 0.62f, paint)
        paint.shader = null

        // Petak rumput tempat dia berdiri.
        paint.shader = RadialGradient(
            cx, groundY, spriteW * 0.52f,
            Color.argb(70, 110, 190, 125), Color.argb(0, 110, 190, 125),
            Shader.TileMode.CLAMP
        )
        canvas.save()
        canvas.translate(cx, groundY)
        canvas.scale(1f, 0.30f)
        canvas.drawCircle(0f, 0f, spriteW * 0.52f, paint)
        canvas.restore()
        paint.shader = null

        // Shadow lembut persis resep ladang: radius 0.24 lebar
        // sprite, alpha 0.26, feather.
        val shRx = spriteW * 0.24f
        val shRy = spriteW * 0.068f
        canvas.save()
        canvas.translate(cx, groundY)
        canvas.scale(1f, shRy / shRx)
        paint.shader = RadialGradient(
            0f, 0f, shRx,
            intArrayOf(
                Color.argb(66, 61, 122, 74), Color.argb(50, 61, 122, 74),
                Color.argb(0, 61, 122, 74)
            ),
            floatArrayOf(0f, 0.65f, 1f), Shader.TileMode.CLAMP
        )
        canvas.drawCircle(0f, 0f, shRx, paint)
        paint.shader = null
        canvas.restore()

        // Bunga kecil pastel di rumput, statis + lembut.
        val flowerColors = intArrayOf(
            Color.parseColor("#f7c3d4"), Color.parseColor("#fff3f6"),
            Color.parseColor("#fde68a"), Color.parseColor("#c4b5fd")
        )
        for (i in 0 until 26) {
            val fx = ((sin(i * 127.1f) * 43758.5453f) % 1f).let {
                if (it < 0) it + 1f else it
            } * w
            val fy = h * 0.55f + ((cos(i * 311.7f) * 12543.123f) % 1f).let {
                if (it < 0) it + 1f else it
            } * h * 0.42f
            paint.color = flowerColors[i % flowerColors.size]
            paint.alpha = 170
            canvas.drawCircle(fx, fy, 2.6f, paint)
            paint.color = Color.parseColor("#f6c453")
            canvas.drawCircle(fx, fy, 1f, paint)
        }
        paint.alpha = 255
    }

    companion object {
        /** Lebar tampil sprite: 92% lebar layar. */
        const val SPRITE_WIDTH_FRACTION = 0.92f

        /**
         * Lebar sprite dibatasi tinggi jg: di landscape sprite
         * 92% lebar = tinggi lewat layar + kepotong panel/back
         * (audit 1.16). Portrait Mi 9T ga berubah.
         */
        fun spriteWidthDp(wDp: Float, hDp: Float): Float =
            min(wDp * SPRITE_WIDTH_FRACTION, hDp * 0.78f / 0.94f)
        /** Garis tanah sprite/shadow, di antara back + panel. */
        const val GROUND_FRACTION = 0.63f
    }

    /** Buat verifikasi: yaw + mode skrng. */
    fun debugState(): String =
        "pet:${info?.id} yaw${"%.2f".format(yaw)} mode:$trickMode " +
            "paceScale:${pace.scale.toInt()}"
}
