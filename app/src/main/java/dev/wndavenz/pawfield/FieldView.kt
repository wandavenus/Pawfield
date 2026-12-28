package dev.wndavenz.pawfield

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RadialGradient
import android.graphics.PorterDuff
import android.graphics.PorterDuffColorFilter
import android.graphics.RectF
import android.graphics.Shader
import android.os.Handler
import android.os.HandlerThread
import android.provider.Settings
import android.view.Choreographer
import android.view.MotionEvent
import android.view.View
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.ceil
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.random.Random

/**
 * Skala render sprite mesin buat lebar tujuan [destWidthPx] di layar:
 * canvas mesin lebarnya scale*2.5 px, jd 1:1 itu destWidthPx/2.5.
 * Dikuantisasi langkah 6 biar bitmap ga dialokasi ulang tiap frame
 * pas hewan jalan menjauh/mendekat, dan dicap di [cap] (skala lama)
 * biar hewan dekat ga lbh berat dr sebelumnya. Render tetap di skala
 * penuh buat semua hewan bikin hewan jauh (ngadep atas, kecil)
 * ke-downscale ~2x pas digambar dan tepi outline-nya kebaca putih
 * di device (2026-12-28); skala ngikutin tujuan ngilangin itu.
 */
internal fun spriteRenderScale(destWidthPx: Float, cap: Float): Float {
    val exact = destWidthPx / 2.5f
    val quantized = (exact / 6f).roundToInt() * 6f
    return quantized.coerceIn(44f, max(44f, cap))
}

/**
 * Gabungan dua rect translucent berurutan (dim cuaca lalu tint
 * waktu) jd satu warna ARGB yg hasil composite-nya sama persis,
 * satu pass full-screen lbh sedikit tiap frame.
 * Warna masuk format 0xAARRGGBB hasil rgba()/Color.argb.
 */
internal fun compositeOverlay(bottom: Int, top: Int): Int {
    val aB = (bottom ushr 24) / 255f
    val aT = (top ushr 24) / 255f
    val aOut = aT + aB * (1f - aT)
    if (aOut <= 0f) return 0
    fun channel(shift: Int): Int {
        val cB = (bottom ushr shift) and 0xFF
        val cT = (top ushr shift) and 0xFF
        return ((cT * aT + cB * aB * (1f - aT)) / aOut).roundToInt().coerceIn(0, 255)
    }
    return ((aOut * 255f).roundToInt().coerceIn(0, 255) shl 24) or
        (channel(16) shl 16) or (channel(8) shl 8) or channel(0)
}

/**
 * Ladang Hewan native: port setia dr Space ladang-hewan (ALL PASS
 * di device). Koordinat kerja = dp (px CSS di Space), canvas
 * diskala density pas gambar. Hewan dirender mesin asli Pitterpat
 * lewat JNI di fps pilihan pemilik (30/45/60, default 45),
 * pace adaptif resep web (fine/sharp ngikutin budget render,
 * perintah pemilik 2026-12-28). Tanpa toast, tanpa teleport.
 */
class FieldView(context: Context) : View(context), Choreographer.FrameCallback {

    private val density = resources.displayMetrics.density
    private val reduced: Boolean = runCatching {
        Settings.Global.getFloat(
            context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f
        ) == 0f
    }.getOrDefault(false)

    private var W = 0f
    private var H = 0f
    private var fieldTop = 0f
    private var fieldBottom = 0f
    private var baseW = 160f
    private var backdrop: Bitmap? = null
    private var placed = false

    // ---------- field tambahan + efek + kunci cuaca/waktu ----------
    var currentField: String = FieldCatalog.DEFAULT_FIELD
        private set
    var fx: FxSettings = FxSettings()
        private set
    var weatherLock: String? = null
        private set
    var timeLockHour: Float? = null
        private set
    private var fieldProps: List<FieldPaint.Prop> = emptyList()
    private class Footprint(val x: Float, val y: Float, val size: Float) {
        var age = 0f
    }
    private val footprints = mutableListOf<Footprint>()
    private val footprintAt = mutableMapOf<String, Float>()

    fun setField(id: String) {
        val v = FieldCatalog.validateField(id)
        if (v == currentField && backdrop != null) return
        // Ganti field di tengah event: event diakhiri bersih,
        // hewan ga ke-snap keluar collider field baru.
        if (evCur != null) endEvent()
        currentField = v
        footprints.clear()
        if (W > 0f) paintBackdrop()
        invalidate()
    }

    fun setFx(value: FxSettings) { fx = value; invalidate() }

    fun setWeatherLock(id: String?) {
        weatherLock = WeatherLock.validate(id)
        if (weatherLock != null) setWeather(weatherLock!!)
        else env.weatherIn = min(env.weatherIn, 5f)
        invalidate()
    }

    fun setTimeLock(hour: Float?) {
        val prev = env.hour
        timeLockHour = hour?.let { TimeLock.validateHour(it) }
        timeLockHour?.let { env.hour = it }
        // Lompat jam lewat mark bangun/tidur tetep memicu
        // pending-nya, sama kek siklus jalan sendiri.
        if (crossedMark(prev, env.hour, 6.3f)) {
            animals.forEachIndexed { i, a ->
                env.pending.add(Pending(env.clock + i * 1.3f + rnd.nextFloat(), a.id, "wake"))
            }
        }
        if (crossedMark(prev, env.hour, 19.6f)) {
            animals.shuffled(rnd).take(3).forEachIndexed { i, a ->
                env.pending.add(Pending(env.clock + i * 2f + rnd.nextFloat() * 2f, a.id, "sleep"))
            }
        }
        invalidate()
    }

    fun weatherSummary(): String = weatherLock?.let {
        "${WeatherLock.label(it)} · dikunci"
    } ?: "Acak · ${WeatherLock.label(env.weather)}"

    fun timeSummary(): String = timeLockHour?.let {
        "Dikunci ${TimeLock.clockLabel(it)} · ${TimeLock.phaseLabel(it)}"
    } ?: "Otomatis · ${TimeLock.clockLabel(env.hour)}"

    fun currentHour(): Float = env.hour
    fun currentWeather(): String = env.weather

    // ---------- tracking camera (fokus hewan) ----------
    // Pencet hewan: kamera zoom-in halus + ngikutin hewan itu
    // selagi dia tetep beraktivitas biasa. Pencet layar di mana
    // aja: zoom-out balik. Dialog info pet di MainActivity
    // dengerin onFocusInfo.
    private var focused: Animal? = null
    private var camZoom = 1f
    private var camCx = 0f
    private var camCy = 0f

    // Teken lama menuju fokus: hewan yg lg diteken + kapan
    // mulai (detik elapsed). Lepas sblm 1 detik = batal.
    private var pressAnimal: Animal? = null
    private var pressStartElapsed = 0f
    private var pressDownX = 0f
    private var pressDownY = 0f

    /** Info hewan terfokus buat dialog ngambang; null = ga fokus. */
    data class PetInfo(
        val id: String, val idx: Int, val displayName: String,
        val species: String, val coat: String, val status: String,
        val moves: Array<String>
    )

    var onFocusInfo: ((PetInfo?) -> Unit)? = null
    private var lastFocusInfo: PetInfo? = null

    /** Ketuk hewan jd trick: activity mainin sfx hewan itu. */
    var onPetTap: ((String) -> Unit)? = null

    /**
     * Bobot audio dr waktu/cuaca ladang skrng (musik siang,
     * jangkrik malam, burung/hujan/angin). Dipoll activity,
     * termasuk pas ladang pause di belakang screen info
     * (keadaan lingkungan beku, audio tetep jalan).
     */
    fun audioWeights(): AudioAssets.LoopWeights = AudioAssets.loopWeights(
        darkness = envDarkness(),
        clear = weatherW("clear"), cloudy = weatherW("cloudy"),
        drizzle = weatherW("drizzle"), rain = weatherW("rain"),
        windy = weatherW("windy")
    )

    private fun petInfo(a: Animal): PetInfo {
        val status = when {
            a.trick != null && a.lastMove in a.def.moves.indices ->
                "lagi ${a.def.moves[a.lastMove].lowercase()}"
            a.trick != null -> "lagi emote"
            a.state == "walk" -> "lagi jalan-jalan"
            a.state == "sit" -> "lagi duduk santai"
            a.state == "sleep" -> "lagi tidur"
            else -> "lagi santai di ladang"
        }
        return PetInfo(
            a.id, a.def.idx, a.def.displayName, a.def.species,
            a.def.coat, status, a.def.moves
        )
    }

    private fun publishFocusInfo() {
        val info = focused?.let { petInfo(it) }
        if (info != lastFocusInfo) {
            lastFocusInfo = info
            onFocusInfo?.invoke(info)
        }
    }

    /** Lepas fokus (zoom-out halus); dipake tap layar + tombol back. */
    fun clearPetFocus() {
        if (focused != null) {
            focused = null
            publishFocusInfo()
        }
    }

    val hasPetFocus: Boolean get() = focused != null

    /**
     * Kamera gerak tiap frame: zoom + pusat di-smoothing ke
     * hewan terfokus (yg tetep jalan/trick/event kek biasa),
     * atw balik ke tampilan penuh klo ga fokus. Pusat diklem
     * biar viewport ga keluar ladang.
     */
    private fun updateCamera(dt: Float) {
        if (W <= 0f) return
        if (camCx == 0f && camCy == 0f) { camCx = W / 2f; camCy = H / 2f }
        // Teken lama nyampe 1 detik: fokus commit, zoom lanjut
        // cepet tp halus dr posisi fase tahan.
        val press = pressAnimal
        if (press != null && focused == null &&
            FocusCamera.holdCommitted(elapsed - pressStartElapsed)
        ) {
            focused = press
            pressAnimal = null
            publishFocusInfo()
        }
        val a = focused
        val holding = if (a == null) pressAnimal else null
        val subject = a ?: holding
        var targetZoom = 1f
        var targetCx = W / 2f
        var targetCy = H / 2f
        var zoomRate = 3.4f
        if (subject != null) {
            val s = depthScale(subject.y) * subject.def.sizeK
            val w = baseW * s
            val h = w * 2.35f / 2.5f
            val focusZoom = FocusCamera.targetZoom(w, W)
            targetZoom = if (holding != null) {
                // Fase tahan: zoom pelan sbg tanda lg ngisi.
                zoomRate = 6f
                FocusCamera.holdZoom(focusZoom, elapsed - pressStartElapsed)
            } else {
                focusZoom
            }
            targetCx = subject.x
            // Hewan ditaro agak di atas tengah biar dialog info
            // pet di bawah ga nutupin dia.
            targetCy = (subject.y - h * 0.34f - subject.lift) +
                H * 0.09f / focusZoom
            if (holding != null) {
                // Pusat cm geser sebagian selama tahan, sisanya
                // nyusul pas commit.
                val p = FocusCamera.holdProgress(elapsed - pressStartElapsed)
                targetCx = W / 2f + (targetCx - W / 2f) * p
                targetCy = H / 2f + (targetCy - H / 2f) * p
            }
        }
        // Balik normal (batal tahan atw keluar fokus) zoom-out
        // pelan halus dr level yg sempet kecapai, bkn snap.
        if (targetZoom == 1f && camZoom > 1f) zoomRate = 2.3f
        camZoom = FocusCamera.smooth(camZoom, targetZoom, dt, zoomRate)
        if (abs(camZoom - targetZoom) < 0.001f) camZoom = targetZoom
        // Pusat ngikutin lbh cepet dr zoom biar hewan ga kabur
        // keluar frame pas dia jalan kenceng (race/chase).
        camCx = FocusCamera.smooth(camCx, targetCx, dt, 5.5f)
        camCy = FocusCamera.smooth(camCy, targetCy, dt, 5.5f)
        val clamped = FocusCamera.clampCenter(camCx, camCy, W, H, camZoom)
        camCx = clamped[0]; camCy = clamped[1]
        publishFocusInfo()
    }

    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    // Sprite digambar diskala (kedalaman): filter bitmap wajib biar
    // tepi outline ga aliasing/pucat pas downscale di GPU.
    private val spritePaint = Paint(Paint.FILTER_BITMAP_FLAG)
    private val rnd = Random.Default

    // Gradient radial gede (bayangan awan, kabut, petak salju)
    // di-pre-render sekali jd bitmap, digambar diskala: blend
    // bitmap lbh murah dr evaluasi shader per pixel di area
    // seluas itu. Alpha puncak dibakar di bitmap, bobot
    // cuaca/musim lewat paint.alpha.
    private val gradientPaint = Paint(Paint.FILTER_BITMAP_FLAG)

    private fun radialBitmap(r: Int, g: Int, b: Int, peakAlpha: Float): Bitmap {
        val size = 256
        val bmp = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        val c = Canvas(bmp)
        val p = Paint(Paint.ANTI_ALIAS_FLAG)
        p.shader = RadialGradient(
            size / 2f, size / 2f, size / 2f,
            rgba(r, g, b, peakAlpha), rgba(r, g, b, 0f), Shader.TileMode.CLAMP
        )
        c.drawCircle(size / 2f, size / 2f, size / 2f, p)
        return bmp
    }

    private val cloudBitmap by lazy { radialBitmap(70, 105, 95, 0.15f) }
    private val fogBitmap by lazy { radialBitmap(244, 248, 246, 0.30f) }
    private val snowBitmap by lazy { radialBitmap(255, 255, 255, 0.5f) }

    /** Gambar [bmp] sbg ellipse pusat ([cx],[cy]) radius ([rx],[ry]). */
    private val radialRect = RectF()
    private fun drawRadial(c: Canvas, bmp: Bitmap, cx: Float, cy: Float,
                           rx: Float, ry: Float, alpha: Float) {
        gradientPaint.alpha = (alpha.coerceIn(0f, 1f) * 255).roundToInt()
        radialRect.set(cx - rx, cy - ry, cx + rx, cy + ry)
        c.drawBitmap(bmp, null, radialRect, gradientPaint)
        gradientPaint.alpha = 255
    }

    private fun depthT(y: Float) =
        max(0f, min(1f, (y - fieldTop) / max(1f, fieldBottom - fieldTop)))

    private fun depthScale(y: Float) = 0.42f + 0.73f * depthT(y).pow(0.85f)

    private fun rgba(r: Int, g: Int, b: Int, a: Float) =
        Color.argb((a.coerceIn(0f, 1f) * 255).roundToInt(), r, g, b)

    private fun hex(s: String) = Color.parseColor(s)

    // ---------- backdrop field katalog ----------
    private fun paintBackdrop() {
        val bw = max(2, (W * density).roundToInt())
        val bh = max(2, (H * density).roundToInt())
        val bmp = Bitmap.createBitmap(bw, bh, Bitmap.Config.ARGB_8888)
        val b = Canvas(bmp)
        b.scale(density, density)
        val props = mutableListOf<FieldPaint.Prop>()
        FieldPaint.paint(b, W, H, currentField, props, density)
        fieldProps = props
        val old = backdrop
        backdrop = bmp
        if (old != null && old !== bmp) old.recycle()
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        val oldW = W; val oldTop = fieldTop; val oldBottom = fieldBottom
        W = w / density; H = h / density
        baseW = max(118f, min(300f, min(W * 0.42f, H * 0.34f)))
        fieldTop = min(H * 0.16f, baseW * 0.30f)
        fieldBottom = H * 0.985f
        if (camZoom <= 1.01f) { camCx = W / 2f; camCy = H / 2f }
        paintBackdrop()
        if (!placed) {
            placeStarts(); placed = true
        } else if (oldW > 0 && oldBottom > oldTop) {
            for (a in animals) {
                a.x *= W / oldW; a.tx *= W / oldW
                a.y = fieldTop + (a.y - oldTop) / (oldBottom - oldTop) * (fieldBottom - fieldTop)
                a.ty = fieldTop + (a.ty - oldTop) / (oldBottom - oldTop) * (fieldBottom - fieldTop)
                a.x = a.x.coerceIn(24f, max(24f, W - 24f))
                a.y = a.y.coerceIn(fieldTop, fieldBottom)
                a.tx = a.tx.coerceIn(24f, max(24f, W - 24f))
                a.ty = a.ty.coerceIn(fieldTop, fieldBottom)
            }
        }
    }

    // ---------- hewan ----------
    class Def(
        val id: String, val idx: Int, val sizeK: Float, val speed: Float,
        val startX: Float, val startY: Float, val hx: Float, val hy: Float,
        val wWalk: Float, val wIdle: Float, val wSit: Float, val wSleep: Float,
        val moves: Array<String>,
        // Buat dialog + screen info pet: nama tampil, spesies, coat.
        val displayName: String, val species: String, val coat: String
    )

    class Trick(val mode: Int, val move: Int, var dur: Float, val chain: Int) {
        var t = 0f
    }

    inner class Animal(val def: Def, i: Int) {
        val id get() = def.id
        var x = 0f; var y = 0f; var tx = 0f; var ty = 0f; var lift = 0f
        var hx: Float; var hy: Float; var thx: Float; var thy: Float
        var state = "idle"
        var timer = 0.6f + i * 0.9f
        var walkPhase = rnd.nextFloat() * 6.28f
        var speedNow = 0f
        var sitAmt = 0f
        var graze = 0f; var grazeAt = 2f + rnd.nextFloat() * 5f
        var leanAmt = 0f; var eyeK = 1f; var lookUp = 0f
        var trick: Trick? = null
        var lastMove = -1
        @Volatile var drift = 0f
        var trickAt = 7f + i * 6f + rnd.nextFloat() * 10f
        var shakeIn = 4f + rnd.nextFloat() * 14f
        val phase = i * 1.7f
        var blinkAt = 1f + rnd.nextFloat() * 3f
        var blinkT = 0f
        // Sprite dirender di thread latar (lihat updatePets):
        // bitmap yg lg tampil dipublish lewat referensi volatile,
        // render berikutnya nulis slot triple-buffer lain biar
        // HWUI ga baca bitmap yg lg dimutasi.
        @Volatile var sprite: Bitmap? = null
        val spriteSlots = arrayOfNulls<Bitmap>(3)
        var spriteSlot = 0
        val buffer: ByteBuffer =
            ByteBuffer.allocateDirect(900 * 900 * 4).order(ByteOrder.nativeOrder())

        init {
            val hl = hypot(def.hx, def.hy)
            hx = def.hx / hl; hy = def.hy / hl; thx = hx; thy = hy
        }
    }

    private val defs = arrayOf(
        Def("dudul", 0, 1f, 1f, 0.16f, 0.55f, 0.8f, 0.35f, 5f, 3f, 2.5f, 1f,
            arrayOf("Awoo", "Play bow", "Roll in something", "Follow a scent", "Dig",
                "Shake off the snow", "Sleep nose under tail", "Bounce like a pup",
                "Dig in and hide"),
            "Dudul", "Serigala", "silver"),
        Def("steve", 1, 1f, 1.12f, 0.72f, 0.34f, -0.85f, 0.3f, 6f, 3f, 2f, 0.7f,
            arrayOf("Pounce like a mouser", "Giggle", "Sniff around", "Roll about",
                "Wrap up in its tail", "Scratch an ear", "Sleep under its tail",
                "Do a happy dance", "Dig in and hide"),
            "Steve", "Rubah", "ember"),
        Def("alex", 2, 1f, 1.35f, 0.86f, 0.72f, -0.7f, -0.45f, 7f, 2.5f, 2f, 0.5f,
            arrayOf("Binky", "Flop over", "Loaf", "Stand up and look", "Wash an ear",
                "Thump", "Snooze stretched out", "Melt", "Dig in and hide"),
            "Alex", "Kelinci", "oat"),
        Def("villager", 3, 1f, 0.68f, 0.38f, 0.22f, 0.55f, 0.6f, 4f, 3f, 3.5f, 1.6f,
            arrayOf("Wear a yuzu", "Take a hot bath", "Chew", "Consider playing",
                "Flop over", "Wiggle its ears", "Nod off", "Be at peace",
                "Dive out of sight"),
            "Villager", "Kapibara", "river"),
        Def("cat", 4, 0.62f, 0.88f, 0.52f, 0.88f, -0.4f, 0.75f, 2.5f, 2f, 3f, 6f,
            arrayOf("Loaf", "Curl into a shrimp", "Make biscuits", "Curl up and sleep",
                "Bat the cursor", "Wash its face", "Have a big stretch", "Purr",
                "Hide in a box"),
            "Cat", "Kucing", "ginger")
    )
    private val animals: List<Animal> = defs.mapIndexed { i, d -> Animal(d, i) }

    init {
        // Force Dark (mode malam sistem/MIUI) nginvert warna di
        // jalur HWUI: outline ink gelap jd putih pas hewan ngadep
        // belakang, daun/bunga/pill ikut keinvert (Mi 9T pemilik,
        // dibuktiin di device 2026-12-28). Ladang punya siklus
        // siang/malam sendiri, jd opt-out total. Tema v29 jg
        // forceDarkAllowed=false, ini lapis keduanya.
        if (android.os.Build.VERSION.SDK_INT >= 29) isForceDarkAllowed = false
        animals[4].state = "sleep"
        animals[4].timer = 14f
        animals[4].sitAmt = 0.85f
        Pitterpat.init()
    }

    private fun placeStarts() {
        for (a in animals) {
            a.x = W * a.def.startX; a.tx = a.x
            a.y = fieldTop + (fieldBottom - fieldTop) * a.def.startY; a.ty = a.y
        }
    }

    private fun byId(id: String) = animals.first { it.id == id }

    private fun pickState(a: Animal) {
        val dark = envDarkness(); val wet = precipW()
        val weights = linkedMapOf(
            "walk" to a.def.wWalk * (1 - dark * 0.45f) * (1 - wet * 0.3f) *
                (1 - weatherW("foggy") * 0.25f),
            "idle" to a.def.wIdle,
            "sit" to a.def.wSit * (1 + wet * 0.4f),
            "sleep" to a.def.wSleep * (1 + dark * 4f) * (1 + seasonW("winter") * 0.5f)
        )
        var total = 0f; for (v in weights.values) total += v
        var r = rnd.nextFloat() * total
        var next = "idle"
        for ((k, v) in weights) { r -= v; if (r <= 0) { next = k; break } }
        if (next == a.state && next != "walk") next = "walk"
        setState(a, next)
    }

    private fun setState(a: Animal, next: String) {
        a.state = next
        when (next) {
            "walk" -> {
                val margin = baseW * 0.2f
                for (tries in 0 until 12) {
                    a.tx = margin + rnd.nextFloat() * max(60f, W - margin * 2)
                    a.ty = fieldTop + rnd.nextFloat().pow(0.8f) * (fieldBottom - fieldTop)
                    if (hypot(a.tx - a.x, (a.ty - a.y) * 1.8f) > W * 0.22f) break
                }
                a.timer = 45f
            }
            "idle" -> { a.timer = 2.5f + rnd.nextFloat() * 4f; turnTo(a, (rnd.nextFloat() - 0.5f) * 2.2f) }
            "sit" -> { a.timer = 4f + rnd.nextFloat() * 6f; turnTo(a, (rnd.nextFloat() - 0.5f) * 1.5f) }
            "sleep" -> a.timer = if (a.id == "cat") 10f + rnd.nextFloat() * 14f
                else 7f + rnd.nextFloat() * 8f
        }
    }

    private fun turnTo(a: Animal, delta: Float) {
        val ang = atan2(a.hy, a.hx) + delta
        a.thx = cos(ang); a.thy = sin(ang)
    }

    // ---------- trick asli upstream ----------
    companion object {
        private val DARK_KEYS = arrayOf(
            floatArrayOf(0f, 1f), floatArrayOf(4.5f, 1f), floatArrayOf(6f, 0.55f),
            floatArrayOf(7.5f, 0.12f), floatArrayOf(9f, 0f), floatArrayOf(17f, 0f),
            floatArrayOf(18.5f, 0.28f), floatArrayOf(19.8f, 0.72f),
            floatArrayOf(21f, 1f), floatArrayOf(24f, 1f)
        )
        private val GOLDEN_KEYS = arrayOf(
            floatArrayOf(0f, 0f), floatArrayOf(5.5f, 0.2f), floatArrayOf(6.5f, 1f),
            floatArrayOf(8f, 0.25f), floatArrayOf(10f, 0f), floatArrayOf(16.5f, 0f),
            floatArrayOf(18.3f, 1f), floatArrayOf(19.5f, 0.35f),
            floatArrayOf(20.5f, 0f), floatArrayOf(24f, 0f)
        )
        private val SEASON_TINTS = mapOf(
            "spring" to Color.argb(26, 168, 242, 168),
            "summer" to Color.argb(23, 52, 176, 84),
            "autumn" to Color.argb(43, 242, 150, 52),
            "winter" to Color.argb(97, 236, 246, 255)
        )
        const val MODE_IDLE = 0
        const val MODE_WALK = 1
        const val MODE_SLEEP = 16
        const val MODE_TRICK = 100
        const val MODE_HIDE = 108
        const val MODE_EMERGE = 109
        const val MODE_WAKE = 110
    }

    private val shakeMove = mapOf("dudul" to 5, "steve" to 3, "alex" to 1, "villager" to 5, "cat" to 5)
    private val sleepMove = mapOf("dudul" to 6, "steve" to 6, "alex" to 6, "villager" to 6, "cat" to 3)
    private val wakeMove = mapOf("dudul" to 7, "steve" to 7, "alex" to 0, "villager" to 5, "cat" to 6)
    private val pleasant = mapOf(
        "dudul" to intArrayOf(0, 1, 7), "steve" to intArrayOf(1, 7, 2),
        "alex" to intArrayOf(0, 1, 3), "villager" to intArrayOf(0, 5, 7),
        "cat" to intArrayOf(2, 7, 5)
    )

    private fun trickSeconds(a: Animal, mode: Int): Float {
        val secs = Pitterpat.moveSeconds(a.def.idx, mode)
        return if (secs.isFinite() && secs != 0f) secs else 3f
    }

    private fun startTrick(a: Animal, moveIdx: Int) {
        if (a.trick != null) return
        val mode = if (moveIdx >= 8) MODE_HIDE else MODE_TRICK + moveIdx
        val secs = trickSeconds(a, mode)
        a.lastMove = moveIdx
        a.trick = Trick(
            mode, moveIdx,
            if (secs < 0) 6f + rnd.nextFloat() * 3f else secs,
            when { secs < 0 -> MODE_WAKE; moveIdx >= 8 -> MODE_EMERGE; else -> 0 }
        )
        a.drift = 0f
        val side = if (a.hx >= 0) 1f else -1f
        val yaw = side * 0.62f - (PI / 2).toFloat()
        a.thx = cos(yaw); a.thy = -sin(yaw)
    }

    private fun randomTrick(a: Animal) {
        val move = when {
            precipW() > 0.35f && rnd.nextFloat() < 0.5f -> shakeMove[a.id]!!
            envDarkness() > 0.65f && rnd.nextFloat() < 0.45f -> sleepMove[a.id]!!
            else -> {
                var m: Int
                do { m = rnd.nextInt(9) } while (m == a.lastMove)
                m
            }
        }
        startTrick(a, move)
    }

    private fun endTrick(a: Animal) {
        val chain = a.trick?.chain ?: 0
        a.trick = null
        a.drift = 0f
        if (chain != 0) {
            a.trick = Trick(chain, -1, max(0.8f, trickSeconds(a, chain)), 0)
        } else {
            setState(a, "idle")
            a.timer = 1.5f + rnd.nextFloat() * 2.5f
        }
        a.trickAt = (24f + rnd.nextFloat() * 34f) * (1 + envDarkness() * 0.9f)
    }

    private fun updateTrick(a: Animal, dt: Float) {
        val tr = a.trick ?: return
        tr.t += dt
        a.speedNow += (0f - a.speedNow) * min(1f, dt * 5f)
        steerHeading(a, dt, 3.2f)
        if (a.drift != 0f) {
            val pxPerUnit = baseW * depthScale(a.y) * a.def.sizeK / 2.5f
            a.x += a.hx * a.drift * pxPerUnit * dt
            a.y += a.hy * a.drift * pxPerUnit * 0.45f * dt
            val margin = baseW * 0.16f
            a.x = a.x.coerceIn(margin, max(margin, W - margin))
            a.y = a.y.coerceIn(fieldTop, fieldBottom)
        }
        if (tr.t >= tr.dur) endTrick(a)
    }

    // ---------- lingkungan: waktu + cuaca + musim ----------
    private val seasonNames = arrayOf("spring", "summer", "autumn", "winter")
    private val weatherNames = arrayOf("clear", "cloudy", "drizzle", "rain", "windy", "foggy")

    private class Pending(var at: Float, val id: String, val kind: String)

    private inner class Env {
        var clock = 0f
        var hour = rnd.nextFloat() * 24f
        var dayLength = 240f + rnd.nextFloat() * 120f
        var weather = "clear"
        var weatherIn = 60f + rnd.nextFloat() * 90f
        val weatherWeights = linkedMapOf(
            "clear" to 1f, "cloudy" to 0f, "drizzle" to 0f,
            "rain" to 0f, "windy" to 0f, "foggy" to 0f
        )
        var season: String = seasonNames[rnd.nextInt(4)]
        var seasonIn = 180f + rnd.nextFloat() * 120f
        val seasonWeights = linkedMapOf(
            "spring" to 0f, "summer" to 0f, "autumn" to 0f, "winter" to 0f
        )
        var rainbow = 0f
        val pending = mutableListOf<Pending>()
        val seed = rnd.nextFloat() * 100f
    }

    private val env = Env()

    init {
        env.seasonWeights[env.season] = 1f
        setWeather(pickWeighted(weatherTable()), true)
    }

    private fun clamp01(v: Float) = v.coerceIn(0f, 1f)

    private fun keyLerp(keys: Array<FloatArray>, hour: Float): Float {
        for (i in 1 until keys.size) {
            if (hour <= keys[i][0]) {
                val a = keys[i - 1]; val b = keys[i]
                val t = (hour - a[0]) / max(0.001f, b[0] - a[0])
                return a[1] + (b[1] - a[1]) * t
            }
        }
        return keys[keys.size - 1][1]
    }

    private fun envDarkness() = keyLerp(DARK_KEYS, env.hour)

    private fun envGolden() = keyLerp(GOLDEN_KEYS, env.hour)

    private fun seasonW(name: String) = env.seasonWeights[name] ?: 0f
    private fun weatherW(name: String) = env.weatherWeights[name] ?: 0f
    private fun precipW() = weatherW("drizzle") * 0.45f + weatherW("rain")
    private fun envSpeedK() =
        (1 - weatherW("foggy") * 0.35f) * (1 - envDarkness() * 0.15f) *
            (1 + weatherW("rain") * 0.12f) * (1 - weatherW("windy") * 0.08f) *
            FieldCatalog.fieldSpeedK(currentField)

    private fun pickWeighted(table: Map<String, Float>): String {
        var total = 0f; for (v in table.values) total += v
        var r = rnd.nextFloat() * total
        for ((k, v) in table) { r -= v; if (r <= 0) return k }
        return "clear"
    }

    private fun weatherTable(): MutableMap<String, Float> {
        val t = when (env.season) {
            "spring" -> mapOf("clear" to 30f, "cloudy" to 25f, "drizzle" to 20f, "rain" to 10f, "windy" to 10f, "foggy" to 5f)
            "summer" -> mapOf("clear" to 45f, "cloudy" to 20f, "drizzle" to 10f, "rain" to 8f, "windy" to 12f, "foggy" to 5f)
            "autumn" -> mapOf("clear" to 25f, "cloudy" to 25f, "drizzle" to 15f, "rain" to 12f, "windy" to 18f, "foggy" to 5f)
            else -> mapOf("clear" to 30f, "cloudy" to 30f, "drizzle" to 15f, "rain" to 10f, "windy" to 10f, "foggy" to 5f)
        }
        val out = t.toMutableMap()
        if (envDarkness() > 0.6f) {
            out["foggy"] = (out["foggy"] ?: 0f) + 10f
            out["clear"] = max(5f, (out["clear"] ?: 0f) - 10f)
        }
        return out
    }

    private fun setWeather(type: String, instant: Boolean = false) {
        if (type !in weatherNames) return
        val wasWet = env.weather == "rain" || env.weather == "drizzle"
        env.weather = type
        env.weatherIn = 60f + rnd.nextFloat() * 90f
        if (instant) for (n in weatherNames) env.weatherWeights[n] = if (n == type) 1f else 0f
        if (wasWet && (type == "clear" || type == "cloudy") && envDarkness() < 0.45f &&
            FieldCatalog.cheerfulWeatherAllowed(currentField))
            env.rainbow = 18f
    }

    private fun setSeason(name: String) {
        if (name !in seasonNames) return
        env.season = name
        env.seasonIn = 180f + rnd.nextFloat() * 120f
    }

    private fun blendWeights(weights: MutableMap<String, Float>, target: String, rate: Float) {
        for (k in weights.keys) {
            val goal = if (k == target) 1f else 0f
            var v = (weights[k] ?: 0f) + (goal - (weights[k] ?: 0f)) * min(1f, rate)
            if (abs(goal - v) < 0.002f) v = goal
            weights[k] = v
        }
    }

    private fun crossedMark(prev: Float, now: Float, mark: Float) =
        (prev < mark && now >= mark) || (now < prev && (mark > prev || mark <= now))

    private fun updateEnv(dt: Float) {
        env.clock += dt
        val prevHour = env.hour
        // Waktu dikunci pemilik: jam diam di preset/slider,
        // siklus lanjut lg pas Jalan Otomatis dipilih.
        if (timeLockHour != null) env.hour = timeLockHour!!
        else env.hour += dt / env.dayLength * 24f
        if (env.hour >= 24f) {
            env.hour -= 24f
            env.dayLength = 240f + rnd.nextFloat() * 120f
        }
        if (crossedMark(prevHour, env.hour, 6.3f)) {
            animals.forEachIndexed { i, a ->
                env.pending.add(Pending(env.clock + i * 1.3f + rnd.nextFloat(), a.id, "wake"))
            }
        }
        if (crossedMark(prevHour, env.hour, 19.6f)) {
            animals.shuffled(rnd).take(3).forEachIndexed { i, a ->
                env.pending.add(Pending(env.clock + i * 2f + rnd.nextFloat() * 2f, a.id, "sleep"))
            }
        }
        env.pending.removeAll { p ->
            if (env.clock < p.at) false else {
                val a = byId(p.id)
                if (a.trick != null || inEvent(a)) {
                    // Sibuk: antri ulang, jangan dibuang.
                    p.at = env.clock + 5f
                    false
                } else {
                    if (p.kind == "wake" && a.state == "sleep") {
                        a.state = "idle"; a.timer = 2f
                        startTrick(a, wakeMove[a.id]!!)
                    } else if (p.kind == "sleep" && (a.state == "idle" || a.state == "sit")) {
                        setState(a, "sleep")
                    }
                    true
                }
            }
        }
        env.weatherIn -= dt
        if (weatherLock != null) {
            // Cuaca dikunci sampe Acak dipilih lg.
            if (env.weather != weatherLock) setWeather(weatherLock!!)
            env.weatherIn = 60f
        } else if (env.weatherIn <= 0) {
            val table = weatherTable()
            table[env.weather] = 0f
            setWeather(pickWeighted(table))
        }
        env.seasonIn -= dt
        if (env.seasonIn <= 0) {
            val others = seasonNames.filter { it != env.season }
            setSeason(others[rnd.nextInt(others.size)])
        }
        blendWeights(env.weatherWeights, env.weather, dt / 9f)
        blendWeights(env.seasonWeights, env.season, dt / 20f)
        if (env.rainbow > 0) env.rainbow -= dt
        if (precipW() > 0.35f) {
            for (a in animals) {
                if (a.trick != null || inEvent(a) ||
                    (a.state != "idle" && a.state != "sit")) continue
                a.shakeIn -= dt
                if (a.shakeIn <= 0) {
                    a.shakeIn = 16f + rnd.nextFloat() * 24f
                    startTrick(a, shakeMove[a.id]!!)
                }
            }
        }
    }

    private fun fx(nx: Float) = nx * W
    private fun fy(ny: Float) = fieldTop + ny * (fieldBottom - fieldTop)
    private fun hash(n: Float): Float {
        val x = sin(n * 127.1f + 311.7f) * 43758.5453f
        return x - kotlin.math.floor(x)
    }

    private fun butterflyAlpha() = if (!FieldCatalog.cheerfulWeatherAllowed(currentField) ||
        currentField == "danau" || currentField == "salju") 0f else clamp01(
        (seasonW("spring") + seasonW("summer")) *
            (weatherW("clear") + weatherW("cloudy") * 0.6f) *
            (1 - envDarkness()) * (1 - precipW())
    )

    private fun paintRainbow(c: Canvas) {
        val progress = 1f - env.rainbow / 18f
        val alpha = sin(progress * PI.toFloat()) * 0.5f * (1 - envDarkness())
        if (alpha > 0.01f) {
            val colors = arrayOf("#f28b82", "#fbbc7a", "#fde68a", "#a7d7a0", "#93c5e8", "#b7a6e3")
            val cx = W / 2; val cy = fy(1.08f)
            val radius = min(W * 0.64f, H * 0.78f)
            paint.style = Paint.Style.STROKE
            paint.strokeCap = Paint.Cap.ROUND
            paint.strokeWidth = baseW * 0.05f
            colors.forEachIndexed { ci, color ->
                paint.color = hex(color)
                paint.alpha = (alpha * 255).roundToInt()
                val r = radius - ci * baseW * 0.052f
                c.drawArc(RectF(cx - r, cy - r * 1.8f, cx + r, cy + r * 1.8f),
                    180f, 180f, false, paint)
            }
            paint.alpha = 255
            paint.style = Paint.Style.FILL
        }
    }

    private fun paintEnvGround(c: Canvas) {
        // Bayangan awan efek (default mati): gumpalan lobed jalan
        // pelan, makin pekat mendung, tetep tipis pas malam.
        if (fx.cloudShadow) {
            val cloudFxW = clamp01(0.45f + weatherW("cloudy") * 0.55f +
                weatherW("rain") * 0.4f - envDarkness() * 0.55f)
            for (i in 0 until 5) {
                val hx = hash(i * 17.3f + env.seed); val hy = hash(i * 6.1f + env.seed)
                val x = ((hx * (W + 560f) + env.clock * (16f + hx * 14f)) % (W + 560f)) - 280f
                val y = hy * H
                val cr = baseW * (1.2f + hx * 1.3f)
                drawRadial(c, cloudBitmap, x, y, cr, cr * 0.42f, cloudFxW * 1.6f)
                drawRadial(c, cloudBitmap, x + cr * 0.45f, y + cr * 0.1f,
                    cr * 0.6f, cr * 0.28f, cloudFxW * 1.4f)
            }
        }
        // Jejak kaki bulet-bulet, cm Ladang Salju.
        if (fx.footprints && FieldCatalog.footprintsAllowed(currentField)) {
            for (f in footprints) {
                val a = (1f - f.age / 14f).coerceIn(0f, 1f)
                paint.color = rgba(150, 185, 220, 0.55f * a)
                c.drawOval(RectF(f.x - f.size, f.y - f.size * 0.55f,
                    f.x + f.size, f.y + f.size * 0.55f), paint)
            }
        }
        if (currentField == "danau") paintLakeLive(c)
        if (fx.reflection && precipW() > 0.25f &&
            currentField != "pantai" && currentField != "danau") {
            for (i in 0 until 7) {
                val hx = hash(i * 12.9f + env.seed); val hy = hash(i * 5.1f + env.seed)
                val px = hx * W; val py = hy * H
                val rx = baseW * (0.35f + hx * 0.4f) * (0.5f + py / H)
                paint.color = rgba(165, 200, 225, 0.4f * precipW())
                c.drawOval(RectF(px - rx, py - rx * 0.28f, px + rx, py + rx * 0.28f), paint)
            }
            paint.alpha = 255
        }
        // Pelangi sesudah hujan: semua field kecuali Kota
        // Berkabut (sama kek Space), bkn cm rumput/bunga.
        if (env.rainbow > 0 && currentField != "tandus") {
            paintRainbow(c)
        }
        // Dekor musim (bunga/daun/petak salju) cm field rumput;
        // field lain warnanya sendiri, ga ditimpa tint musim.
        if (currentField != "rumput" && currentField != "bunga") {
            paint.alpha = 255
            return
        }
        val tints = SEASON_TINTS
        for (name in seasonNames) {
            val wgt = seasonW(name)
            if (wgt < 0.02f) continue
            paint.color = tints[name]!!
            paint.alpha = (wgt * Color.alpha(tints[name]!!)).roundToInt()
            c.drawRect(0f, 0f, W, H, paint)
        }
        paint.alpha = 255
        val spring = seasonW("spring"); val summer = seasonW("summer")
        val autumn = seasonW("autumn"); val winter = seasonW("winter")
        if (spring > 0.03f || summer > 0.03f || autumn > 0.03f) {
            val flowerColors = intArrayOf(hex("#f7c3d4"), hex("#fff3f6"), hex("#fde68a"), hex("#c4b5fd"))
            val leafColors = intArrayOf(hex("#e8833a"), hex("#d95f43"), hex("#f2b04a"), hex("#b85c38"))
            for (i in 0 until 80) {
                val hx = hash(i * 3.1f + 7f); val hy = hash(i * 7.7f + 3f)
                val x = hx * W; val y = hy.pow(1.2f) * H
                val size = 1.6f + (y / H) * 3.4f
                if (spring > 0.03f) {
                    paint.color = flowerColors[i % flowerColors.size]
                    paint.alpha = (spring * 0.85f * 255).roundToInt()
                    c.drawCircle(x, y, size, paint)
                    paint.color = hex("#f6c453")
                    paint.alpha = (spring * 0.85f * 255).roundToInt()
                    c.drawCircle(x, y, size * 0.38f, paint)
                }
                if (summer > 0.03f && i % 2 == 0) {
                    paint.color = hex("#2f8f57")
                    paint.alpha = (summer * 0.25f * 255).roundToInt()
                    c.save(); c.translate(x, y); c.rotate(hx * 171.9f)
                    c.drawOval(RectF(-size * 1.5f, -size * 0.8f, size * 1.5f, size * 0.8f), paint)
                    c.restore()
                }
                if (autumn > 0.03f) {
                    paint.color = leafColors[i % leafColors.size]
                    paint.alpha = (autumn * 0.8f * 255).roundToInt()
                    c.save(); c.translate(x, y); c.rotate(hx * 360f)
                    c.drawOval(RectF(-size * 1.7f, -size * 0.95f, size * 1.7f, size * 0.95f), paint)
                    c.restore()
                }
            }
            paint.alpha = 255
        }
        if (winter > 0.03f) {
            for (i in 0 until 30) {
                val hx = hash(i * 5.9f + 11f); val hy = hash(i * 9.3f + 5f)
                val x = hx * W; val y = hy.pow(1.15f) * H
                val rx = (26f + hx * 60f) * (0.4f + y / H)
                drawRadial(c, snowBitmap, x, y, rx, rx * 0.34f, winter)
            }
        }
    }

    private val timeTint = arrayOf(
        floatArrayOf(0f, 16f, 26f, 70f, 0.50f), floatArrayOf(4.5f, 16f, 26f, 70f, 0.48f),
        floatArrayOf(5.5f, 74f, 62f, 118f, 0.36f), floatArrayOf(6.5f, 255f, 148f, 88f, 0.20f),
        floatArrayOf(8f, 255f, 222f, 168f, 0.06f), floatArrayOf(11f, 255f, 255f, 244f, 0f),
        floatArrayOf(15f, 255f, 242f, 205f, 0.04f), floatArrayOf(17.5f, 255f, 182f, 96f, 0.15f),
        floatArrayOf(18.8f, 255f, 116f, 78f, 0.25f), floatArrayOf(19.8f, 88f, 68f, 140f, 0.38f),
        floatArrayOf(21f, 18f, 28f, 74f, 0.50f), floatArrayOf(24f, 16f, 26f, 70f, 0.50f)
    )

    /** Danau Cermin live: glitter jam + riak kaki. */
    private fun paintLakeLive(c: Canvas) {
        val t = env.clock
        val dark = envDarkness(); val golden = envGolden()
        val glitter = max(golden, dark * 0.8f) + 0.25f
        for (i in 0 until 70) {
            val hx = hash(i * 3.9f + env.seed); val hy = hash(i * 7.1f + env.seed)
            val tw = 0.4f + 0.6f * abs(sin(t * 2.2f + i * 2.7f))
            paint.color = if (golden > dark) rgba(255, 205, 120, glitter * tw * 0.8f)
                else rgba(230, 240, 255, glitter * tw * 0.7f)
            val gx = W * 0.5f + (hx - 0.5f) * W * (0.25f + hy * 0.6f)
            c.drawOval(RectF(gx - 5f - hx * 9f, hy * H - 1.2f,
                gx + 5f + hx * 9f, hy * H + 1.2f), paint)
        }
        if (dark > 0.35f) {
            for (i in 0 until 60) {
                val hx = hash(i * 5.7f + 31f); val hy = hash(i * 9.9f + 17f)
                paint.color = rgba(255, 252, 240, dark * 0.65f *
                    (0.5f + 0.5f * abs(sin(t * 1.4f + i))))
                c.drawCircle(hx * W, hy * H, 1f + hx * 1.3f, paint)
            }
        }
        paint.style = Paint.Style.STROKE; paint.strokeWidth = 1.6f
        for (a in animals) {
            val moving = a.speedNow > 8f
            val cycle = (t * if (moving) 0.9f else 0.35f + a.phase) % 1f
            val s = depthScale(a.y) * a.def.sizeK
            val r = baseW * s * (0.16f + cycle * 0.3f)
            paint.color = rgba(255, 255, 255, (1f - cycle) * 0.5f)
            c.drawOval(RectF(a.x - r, a.y - r * 0.32f, a.x + r, a.y + r * 0.32f), paint)
        }
        paint.style = Paint.Style.FILL; paint.alpha = 255
    }

    private fun paintEnvFront(c: Canvas) {
        val t = env.clock
        val particleK = if (reduced) 0.45f else 1f
        val dark = envDarkness(); val golden = envGolden()
        val dim = weatherW("cloudy") * 0.10f + weatherW("rain") * 0.16f + weatherW("foggy") * 0.05f
        var tint: FloatArray? = null
        for (i in 1 until timeTint.size) {
            if (env.hour <= timeTint[i][0]) {
                val a = timeTint[i - 1]; val b = timeTint[i]
                val f = (env.hour - a[0]) / max(0.001f, b[0] - a[0])
                tint = FloatArray(4) { k -> a[k + 1] + (b[k + 1] - a[k + 1]) * f }
                break
            }
        }
        // Dim cuaca + tint waktu digabung satu rect (hasil sama,
        // satu pass full-screen lbh sedikit tiap frame).
        val dimColor = if (dim > 0.005f) rgba(90, 110, 132, dim) else 0
        // Kota Berkabut: kabut makan warna jam (Space x0.4).
        val tintK = if (currentField == "tandus") 0.4f else 1f
        val tintColor = if (tint != null && tint[3] * tintK > 0.004f)
            rgba(tint[0].roundToInt(), tint[1].roundToInt(),
                tint[2].roundToInt(), tint[3] * tintK)
        else 0
        val overlay = compositeOverlay(dimColor, tintColor)
        if (overlay != 0) {
            paint.color = overlay
            c.drawRect(0f, 0f, W, H, paint)
        }
        if (dark > 0.3f) {
            for (i in 0 until 90) {
                val hx = hash(i * 6.3f + 21f); val hy = hash(i * 11.1f + 9f)
                val tw = 0.45f + 0.55f * abs(sin(t * 1.3f + i * 2.4f))
                paint.color = rgba(255, 252, 230,
                    (dark - 0.3f) / 0.7f * 0.75f * tw * (1 - precipW()) *
                        (1 - weatherW("cloudy") * 0.7f))
                c.drawCircle(hx * W, hy.pow(1.6f) * H * 0.85f, 0.8f + hx * 1.4f, paint)
            }
        }
        val fireflyW = if (FieldCatalog.cheerfulWeatherAllowed(currentField))
            clamp01(dark * 1.1f + golden * 0.55f - 0.25f) * (1 - precipW()) else 0f
        if (fireflyW > 0.03f) {
            val flies = (26 * particleK).roundToInt()
            for (i in 0 until flies) {
                val hx = hash(i * 4.3f + env.seed); val hy = hash(i * 8.7f + env.seed)
                val x = hx * W + sin(t * (0.4f + hx * 0.5f) + i * 2.1f) * 34f
                val y = fy(0.15f + hy * 0.75f) + cos(t * (0.5f + hy * 0.4f) + i * 1.3f) * 20f
                val pulse = 0.45f + 0.55f * abs(sin(t * 1.6f + i * 1.9f))
                val r = 9f + hx * 8f
                paint.shader = RadialGradient(
                    x, y, r, rgba(255, 240, 170, 0.8f * fireflyW * pulse),
                    rgba(255, 240, 170, 0f), Shader.TileMode.CLAMP
                )
                c.drawCircle(x, y, r, paint)
                paint.shader = null
                paint.color = rgba(255, 250, 210, 0.95f * fireflyW * pulse)
                c.drawCircle(x, y, 1.8f, paint)
            }
        }
        val fogW = weatherW("foggy")
        if (fogW > 0.02f) {
            paint.color = rgba(238, 244, 242, 0.12f * fogW)
            c.drawRect(0f, 0f, W, H, paint)
            for (i in 0 until 7) {
                val hx = hash(i * 8.9f + env.seed); val hy = hash(i * 3.7f + env.seed)
                val x = ((hx * (W + 480f) + t * (9f + hx * 8f)) % (W + 480f)) - 240f
                val y = (0.08f + hy * 0.88f) * H
                val fr = baseW * (1.4f + hx * 1.6f)
                drawRadial(c, fogBitmap, x, y, fr, fr * 0.30f, fogW)
            }
        }
        // Hujan jd salju pas musim winter (desain Space, semua
        // field) + selalu di Ladang Salju. Kota Berkabut cm
        // abu, salju ga ikut turun di sana.
        val winter = when (currentField) {
            "salju" -> 1f
            "tandus" -> 0f
            else -> seasonW("winter")
        }
        val rainA = precipW() * (1 - winter)
        val snowA = precipW() * winter
        if (rainA > 0.02f) {
            val drops = (170 * rainA * particleK).roundToInt()
            paint.style = Paint.Style.STROKE
            paint.strokeCap = Paint.Cap.ROUND
            paint.color = rgba(150, 195, 232, 0.55f * clamp01(rainA + 0.25f))
            paint.strokeWidth = 1.6f
            val path = Path()
            for (i in 0 until drops) {
                val hx = hash(i + env.seed); val hy = hash(i * 3.7f + env.seed)
                val x = ((hx * (W + 120f) + t * 95f) % (W + 120f)) - 60f
                val y = ((hy * (H + 80f) + t * (600f + hx * 280f)) % (H + 80f)) - 40f
                path.moveTo(x, y); path.lineTo(x - 5f, y + 15f)
            }
            c.drawPath(path, paint)
            paint.strokeWidth = 1.2f
            for (i in 0 until 26) {
                val hx = hash(i * 9.1f + env.seed); val hy = hash(i * 5.3f + env.seed)
                val phase = (t * 1.4f + hx) % 1f
                paint.color = rgba(205, 232, 250, rainA * (1 - phase) * 0.8f)
                val r = 3f + phase * 9f
                c.drawOval(RectF(hx * W - r, hy * H - r * 0.35f, hx * W + r, hy * H + r * 0.35f), paint)
            }
            paint.style = Paint.Style.FILL
        }
        val ambientSnow = winter * (weatherW("clear") + weatherW("cloudy")) * 0.35f
        if (snowA + ambientSnow > 0.02f) {
            val flakes = ((130 * snowA + 60 * ambientSnow) * particleK).roundToInt()
            for (i in 0 until flakes) {
                val hx = hash(i * 2.3f + env.seed); val hy = hash(i * 6.7f + env.seed)
                val y = ((hy * (H + 40f) + t * (26f + hx * 30f)) % (H + 40f)) - 20f
                val x = hx * W + sin(t * (0.6f + hx) + i * 1.9f) * 22f
                paint.color = rgba(255, 255, 255,
                    clamp01(snowA + ambientSnow) * (0.5f + hx * 0.5f) * 0.9f)
                c.drawCircle(x, y, 1.4f + hx * 2.4f, paint)
            }
        }
        val windW = if (currentField == "tandus") 0f else weatherW("windy")
        if (windW > 0.02f) {
            val windColors = when {
                seasonW("autumn") > 0.5f -> arrayOf("#e8833a", "#f2b04a", "#d95f43", "#c9e88a")
                seasonW("spring") > 0.5f -> arrayOf("#f7c3d4", "#fff3f6", "#a7d7a0", "#c9e88a")
                else -> arrayOf("#8fce7e", "#c9e88a", "#f6d47c", "#a7d7a0")
            }
            val bits = (44 * windW * particleK).roundToInt()
            for (i in 0 until bits) {
                val hx = hash(i * 1.3f + env.seed); val hy = hash(i * 7.9f + env.seed)
                val x = ((hx * (W + 160f) + t * (250f + hx * 230f)) % (W + 160f)) - 80f
                val y = hy * H + sin(t * 3f + i * 1.7f) * 20f
                c.save()
                c.translate(x, y)
                c.rotate((t * (2f + hx * 3f) + i) * 57.2958f)
                paint.color = hex(windColors[i % windColors.size])
                paint.alpha = (windW * 0.85f * 255).roundToInt()
                val rx = 6f + hx * 5f; val ry = 3f + hx * 2.5f
                c.drawOval(RectF(-rx, -ry, rx, ry), paint)
                c.restore()
            }
            paint.alpha = 255
        }
        val fallW = if (!FieldCatalog.cheerfulWeatherAllowed(currentField) ||
            currentField == "danau" || currentField == "salju") 0f else
            max(seasonW("spring"), seasonW("autumn")) *
            (1 - precipW()) * (1 - windW * 0.6f)
        if (fallW > 0.03f) {
            val autumn = seasonW("autumn") > seasonW("spring")
            val fallColors = if (autumn) arrayOf("#e8833a", "#f2b04a", "#d95f43")
                else arrayOf("#f7c3d4", "#fff3f6", "#f7c3d4")
            val falling = (36 * fallW * particleK).roundToInt()
            for (i in 0 until falling) {
                val hx = hash(i * 2.9f + env.seed); val hy = hash(i * 6.1f + env.seed)
                val y = ((hy * (H + 60f) + t * (24f + hx * 30f)) % (H + 60f)) - 30f
                val x = hx * W + sin(t * 0.8f + i * 1.7f) * 28f
                c.save()
                c.translate(x, y)
                c.rotate(sin(t * 1.3f + i) * 0.9f * 57.2958f)
                paint.color = hex(fallColors[i % fallColors.size])
                paint.alpha = (fallW * 0.9f * 255).roundToInt()
                val rx = 5f + hx * 4f; val ry = 3f + hx * 2f
                c.drawOval(RectF(-rx, -ry, rx, ry), paint)
                c.restore()
            }
            paint.alpha = 255
        }
        // Partikel ambient otomatis (tanpa toggle): serbuk sari
        // siang cerah, abu jatuh di Kota Berkabut.
        val pollenW = clamp01((1f - dark) * (weatherW("clear") + weatherW("cloudy") * 0.5f) *
            (1f - precipW())) * if (currentField == "tandus") 0f else 1f
        if (pollenW > 0.03f) {
            val motes = (42 * pollenW * particleK).roundToInt()
            for (i in 0 until motes) {
                val hx = hash(i * 4.7f + env.seed); val hy = hash(i * 8.3f + env.seed)
                val x = hx * W + sin(t * (0.3f + hx * 0.4f) + i * 1.7f) * 26f
                val y = ((hy * (H + 40f) + t * (7f + hx * 9f)) % (H + 40f)) - 20f
                paint.color = rgba(255, 240, 170, 0.55f * pollenW *
                    (0.5f + 0.5f * abs(sin(t * 1.8f + i * 2.3f))))
                c.drawCircle(x, y, 1.4f + hx * 1.8f, paint)
            }
        }
        if (currentField == "tandus") {
            // Lapisan depan Kota Berkabut, port paintFogFront
            // Space: wash kelabu-hijau, dinding kabut nelen yg
            // jauh, bank kabut bergeser, abu jatuh (pucat +
            // gelap, bkn salju), lampu foreground flicker.
            paint.shader = null; paint.style = Paint.Style.FILL
            paint.color = rgba(122, 138, 130, 0.10f)
            c.drawRect(0f, 0f, W, H, paint)
            paint.shader = LinearGradient(0f, 0f, 0f, H * 0.58f,
                intArrayOf(rgba(216, 222, 218, 0.44f),
                    rgba(212, 219, 214, 0.2f), rgba(212, 219, 214, 0f)),
                floatArrayOf(0f, 0.55f, 1f), Shader.TileMode.CLAMP)
            c.drawRect(0f, 0f, W, H * 0.58f, paint)
            paint.shader = null
            for (i in 0 until 6) {
                val hx = hash(i * 8.9f + env.seed)
                val hy = hash(i * 3.7f + env.seed)
                val x = ((hx * (W + 560f) + t * (6f + hx * 7f)) % (W + 560f)) - 280f
                val fr = baseW * (1.6f + hx * 1.8f)
                drawRadial(c, fogBitmap, x, (0.1f + hy * 0.82f) * H,
                    fr, fr * 0.26f, (0.13f + hy * 0.08f) / 0.30f)
            }
            val ash = (95 * particleK).roundToInt()
            for (i in 0 until ash) {
                val ax = hash(i * 2.3f + env.seed)
                val ay = hash(i * 6.7f + env.seed)
                val yy = ((ay * (H + 40f) + t * (15f + ax * 22f)) % (H + 40f)) - 20f
                var xx = ax * W + sin(t * (0.5f + ax * 0.7f) + i * 1.9f) * 26f +
                    (t * 4f) % 40f
                xx = ((xx % (W + 30f)) + W + 30f) % (W + 30f) - 15f
                val darkFlake = hash(i * 4.1f + env.seed) < 0.3f
                paint.color = if (darkFlake)
                    rgba(76, 84, 80, 0.28f + ax * 0.45f)
                else rgba(232, 234, 228, 0.28f + ax * 0.45f)
                c.save(); c.translate(xx, yy)
                c.rotate(sin(t + i) * 0.8f * 57.2958f)
                val rx = 1.1f + ax * 1.9f; val ry = 0.8f + ax * 1.2f
                c.drawOval(RectF(-rx, -ry, rx, ry), paint)
                c.restore()
            }
            // lampu foreground flicker: stabil, dropout singkat
            // beberapa kali semenit, buzzing di tepi
            val step = (t * 9f).toInt()
            val flick = if (hash(step * 1.37f) < 0.1f) 0.25f
                else 0.82f + 0.18f * sin(t * 47f) * hash(step * 2.11f)
            paint.shader = RadialGradient(W * 0.135f, H * 0.345f,
                baseW * 1.05f,
                intArrayOf(rgba(248, 204, 128, 0.2f * flick),
                    rgba(248, 204, 128, 0f)),
                null, Shader.TileMode.CLAMP)
            c.drawCircle(W * 0.135f, H * 0.345f, baseW * 1.05f, paint)
            paint.shader = null; paint.alpha = 255
        }
        val bAlpha = butterflyAlpha()
        if (bAlpha > 0.03f) {
            val bx = W * (0.5f + 0.38f * sin(env.clock * 0.21f + env.seed))
            val by = fy(0.45f + 0.25f * sin(env.clock * 0.33f + env.seed * 2f))
            val flap = abs(cos(t * 15f)) * 0.85f + 0.15f
            val wing = baseW * 0.085f
            c.save()
            c.translate(bx, by + sin(t * 6f) * 4f)
            for (dirSign in intArrayOf(-1, 1)) {
                paint.color = hex("#f6a85c")
                paint.alpha = (bAlpha * 255).roundToInt()
                c.save()
                c.translate(dirSign * wing * flap, -wing * 0.25f)
                c.rotate(dirSign * -0.5f * 57.2958f)
                c.drawOval(RectF(-wing * flap, -wing * 0.72f, wing * flap, wing * 0.72f), paint)
                c.restore()
                paint.color = hex("#f7c3d4")
                paint.alpha = (bAlpha * 255).roundToInt()
                c.save()
                c.translate(dirSign * wing * flap * 0.85f, wing * 0.42f)
                c.rotate(dirSign * 0.5f * 57.2958f)
                c.drawOval(
                    RectF(-wing * flap * 0.72f, -wing * 0.5f, wing * flap * 0.72f, wing * 0.5f),
                    paint
                )
                c.restore()
            }
            paint.color = hex("#5a4a52")
            paint.alpha = (bAlpha * 255).roundToInt()
            c.drawOval(RectF(-wing * 0.16f, -wing * 0.62f, wing * 0.16f, wing * 0.62f), paint)
            paint.style = Paint.Style.STROKE
            paint.strokeWidth = 1.4f
            val path = Path()
            path.moveTo(0f, -wing * 0.55f)
            path.quadTo(-wing * 0.4f, -wing * 1.05f, -wing * 0.62f, -wing * 1.1f)
            path.moveTo(0f, -wing * 0.55f)
            path.quadTo(wing * 0.4f, -wing * 1.05f, wing * 0.62f, -wing * 1.1f)
            c.drawPath(path, paint)
            paint.style = Paint.Style.FILL
            paint.alpha = 255
            c.restore()
        }
    }

    // ---------- event sosial random ----------
    private class Event(val type: String, val dur: Float) {
        var t = 0f
        var seed = 0f
        var angles = mutableMapOf<String, Float>()
        var turn = 0
        var nextTrickAt = 10f
        var order: List<String> = emptyList()
        var dir = 1f
        var angle = 0f
        var waypoint = floatArrayOf(0.5f, 0.5f)
        var burstUntil = 0f
        var center = floatArrayOf(0.5f, 0.55f)
        var slots = mutableMapOf<String, FloatArray>()
        var lanes = mutableMapOf<String, Float>()
        var factor = mutableMapOf<String, Float>()
        var finished = mutableSetOf<String>()
        var phase = "lineup"
        var winner: String? = null
        var woke = false
        // Event mini: peserta di order, bubble chat di atas
        // speaker (atau hati di atas laughIds buat becanda).
        var speakerId: String? = null
        var bubbleStart = 0f
        var bubbleDur = 0f
        var laughIds: Set<String> = emptySet()
        var performerIdx = 0
    }

    private val eventDurs = EventCatalog.DURATIONS
    private var evCur: Event? = null
    private var evNextIn = EventCatalog.delaySeconds(rnd.nextFloat())
    private var evLast = ""

    private fun envelope(t: Float, dur: Float, fadeIn: Float, fadeOut: Float) =
        max(0f, min(1f, min(t / fadeIn, (dur - t) / fadeOut)))

    private fun startEvent(type: String) {
        val ev = Event(type, eventDurs[type] ?: 20f)
        ev.seed = rnd.nextFloat() * 100f
        when (type) {
            "picnic" -> {
                animals.shuffled(rnd).forEachIndexed { i, a ->
                    ev.angles[a.id] = (-PI / 2 + i * PI * 2 / animals.size).toFloat()
                }
            }
            "parade" -> {
                ev.order = listOf("dudul", "steve", "alex", "villager", "cat")
                ev.dir = if (rnd.nextFloat() < 0.5f) 1f else -1f
                val lead = byId("dudul")
                ev.angle = atan2((lead.y - fy(0.52f)) / 0.34f, (lead.x - fx(0.5f)) / 0.36f)
            }
            "chase" -> {
                ev.order = listOf("alex", "steve", "dudul", "cat", "villager")
                ev.waypoint = floatArrayOf(
                    0.15f + rnd.nextFloat() * 0.7f, 0.2f + rnd.nextFloat() * 0.65f
                )
            }
            "nap" -> {
                ev.center = floatArrayOf(
                    0.36f + rnd.nextFloat() * 0.28f, 0.45f + rnd.nextFloat() * 0.2f
                )
                animals.forEachIndexed { i, a ->
                    val ang = i * PI * 2 / animals.size + 0.5
                    ev.slots[a.id] = floatArrayOf(cos(ang).toFloat(), sin(ang).toFloat())
                }
            }
            "race" -> {
                val lanes = mutableListOf(0.16f, 0.35f, 0.54f, 0.73f, 0.9f).shuffled(rnd)
                animals.forEachIndexed { i, a -> ev.lanes[a.id] = lanes[i] }
                for (a in animals) {
                    ev.factor[a.id] = when (a.id) {
                        "alex" -> 1.05f + rnd.nextFloat() * 0.2f
                        "villager" -> 0.82f + rnd.nextFloat() * 0.24f
                        else -> 0.92f + rnd.nextFloat() * 0.3f
                    }
                }
            }
            in EventCatalog.MINI -> {
                // Peserta acak; titik kumpul di tengah-tengah
                // mereka (diklem ke area tengah field) biar
                // jalan masuknya ga jauh. Sapa ketemu di titik
                // tengah field-ish, bkn di posisi salah satu.
                val picked = animals.shuffled(rnd)
                    .take(EventCatalog.participants(type))
                ev.order = picked.map { it.id }
                ev.center = if (type == "greet") floatArrayOf(
                    0.35f + rnd.nextFloat() * 0.3f,
                    0.4f + rnd.nextFloat() * 0.3f
                ) else floatArrayOf(
                    (picked.map { it.x }.average().toFloat() / max(1f, W))
                        .coerceIn(0.3f, 0.7f),
                    ((picked.map { it.y }.average().toFloat() - fieldTop) /
                        max(1f, fieldBottom - fieldTop)).coerceIn(0.35f, 0.75f)
                )
                picked.forEachIndexed { i, a ->
                    ev.angles[a.id] = when (type) {
                        "chat", "greet" -> if (i == 0) PI.toFloat() else 0f
                        "story" -> (-PI / 2 + i * PI * 2 / 3).toFloat()
                        else -> 0f // joke: slot diatur per peran
                    }
                }
                ev.nextTrickAt = 2.2f
            }
        }
        val scoped = if (type in EventCatalog.MINI)
            animals.filter { it.id in ev.order } else animals
        for (a in scoped) a.graze = 0f
        evCur = ev
        evLast = type
    }

    /** Hewan ini lg dikontrol event? Mini cm peserta. */
    private fun inEvent(a: Animal): Boolean {
        val ev = evCur ?: return false
        return ev.type !in EventCatalog.MINI || a.id in ev.order
    }

    private fun endEvent() {
        val ev = evCur
        evCur = null
        evNextIn = EventCatalog.delaySeconds(rnd.nextFloat())
        // Event mini: cm peserta yg direset; pet lain lg
        // bebas jalan/trick, jangan diganggu.
        val scoped = if (ev != null && ev.type in EventCatalog.MINI)
            animals.filter { it.id in ev.order } else animals
        for (a in scoped) {
            a.leanAmt = 0f; a.eyeK = 1f; a.lookUp = 0f
            if (a.trick == null) {
                a.state = "idle"
                a.timer = 1f + rnd.nextFloat() * 2.5f
                a.trickAt = max(a.trickAt, 14f + rnd.nextFloat() * 20f)
            }
        }
    }

    private fun updateEvent(dt: Float) {
        val ev = evCur
        if (ev == null) {
            evNextIn -= dt
            if (evNextIn <= 0) {
                when {
                    animals.any { it.trick != null } -> evNextIn = 3f
                    envDarkness() > 0.65f && rnd.nextFloat() < 0.65f ->
                        evNextIn = 35f + rnd.nextFloat() * 35f
                    else -> {
                        val types = eventDurs.keys.filter { type ->
                            type != evLast &&
                                !(weatherW("rain") > 0.5f && (type == "picnic" || type == "race"))
                        }
                        startEvent(types[rnd.nextInt(types.size)])
                    }
                }
            }
            return
        }
        ev.t += dt
        if (ev.t >= ev.dur) { endEvent(); return }
        if ((ev.type == "picnic" || ev.type == "race") && weatherW("rain") > 0.65f) {
            endEvent(); return
        }
        when (ev.type) {
            "picnic" -> {
                if (ev.t >= ev.nextTrickAt && ev.t < ev.dur - 5f) {
                    ev.nextTrickAt = ev.t + 4.5f
                    for (k in animals.indices) {
                        val a = animals[(ev.turn + k) % animals.size]
                        if (a.trick == null) {
                            ev.turn = (ev.turn + k + 1) % animals.size
                            val moves = pleasant[a.id]!!
                            startTrick(a, moves[rnd.nextInt(moves.size)])
                            break
                        }
                    }
                }
            }
            "parade" -> ev.angle += dt * 0.24f * ev.dir
            "chase" -> {
                val alex = byId("alex"); val steve = byId("steve")
                val d = hypot(alex.x - steve.x, (alex.y - steve.y) / 0.45f)
                if (d < baseW * 0.5f && ev.t > ev.burstUntil) {
                    ev.burstUntil = ev.t + 1.6f
                    ev.waypoint = floatArrayOf(
                        if (alex.x < W / 2) 0.82f else 0.18f,
                        0.2f + rnd.nextFloat() * 0.65f
                    )
                }
            }
            "nap" -> {
                if (ev.t >= ev.dur - 4.5f && !ev.woke) {
                    ev.woke = true
                    val cat = byId("cat"); val alex = byId("alex")
                    if (cat.trick == null) startTrick(cat, 6)
                    if (alex.trick == null) startTrick(alex, 0)
                }
            }
            "chat", "story" -> {
                // Gantian ngomong tiap 2,4 dtk sesudah kumpul;
                // bubble + angguk di speaker, yg lain nyimak.
                if (ev.t >= 2f && ev.t < ev.dur - 1.2f &&
                    ev.t >= ev.bubbleStart + ev.bubbleDur
                ) {
                    ev.speakerId = ev.order[ev.turn % ev.order.size]
                    ev.turn++
                    ev.bubbleStart = ev.t
                    ev.bubbleDur = 2.4f
                }
                if (ev.t >= ev.dur - 1.2f) ev.speakerId = null
            }
            "greet" -> {
                // Bubble sapa bergantian, trick lambai/putar
                // gantian di 2,2 + 5,2 dtk, trus pisah.
                if (ev.t >= 1.6f && ev.t < ev.dur - 2.5f &&
                    ev.t >= ev.bubbleStart + ev.bubbleDur
                ) {
                    ev.speakerId = ev.order[ev.turn % ev.order.size]
                    ev.turn++
                    ev.bubbleStart = ev.t
                    ev.bubbleDur = 1.8f
                }
                if (ev.t >= ev.dur - 2.5f) ev.speakerId = null
                if (ev.t >= ev.nextTrickAt && ev.nextTrickAt < ev.dur - 2.5f) {
                    val a = byId(ev.order[if (ev.nextTrickAt < 4f) 0 else 1])
                    if (a.trick == null) {
                        val moves = pleasant[a.id]!!
                        startTrick(a, moves[rnd.nextInt(moves.size)])
                    }
                    ev.nextTrickAt += 3f
                }
            }
            "joke" -> {
                // Satu pet trick, dua lain ketawa (hati +
                // lompat kecil); performer ganti di tengah.
                if (ev.t >= ev.nextTrickAt && ev.t < ev.dur - 2f) {
                    val performer = byId(ev.order[ev.performerIdx])
                    if (performer.trick == null) {
                        val moves = pleasant[performer.id]!!
                        startTrick(performer, moves[rnd.nextInt(moves.size)])
                    }
                    ev.laughIds = ev.order
                        .filterIndexed { i, _ -> i != ev.performerIdx }
                        .toSet()
                    ev.bubbleStart = ev.t + 0.6f
                    ev.bubbleDur = 2.6f
                    ev.performerIdx = (ev.performerIdx + 1) % ev.order.size
                    ev.nextTrickAt = ev.t + 5.5f
                }
                if (ev.t >= ev.bubbleStart + ev.bubbleDur) {
                    ev.laughIds = emptySet()
                }
            }
            "race" -> {
                if (ev.phase == "lineup") {
                    val ready = animals.all { a ->
                        abs(a.x - fx(0.13f)) < baseW * 0.35f &&
                            abs(a.y - fy(ev.lanes[a.id] ?: 0.5f)) < baseW * 0.2f
                    }
                    if (ready || ev.t > 9f) ev.phase = "run"
                }
            }
        }
    }

    // ---------- gerakan bersama ----------
    private fun steerHeading(a: Animal, dt: Float, rate: Float) {
        val steer = min(1f, dt * rate)
        a.hx += (a.thx - a.hx) * steer
        a.hy += (a.thy - a.hy) * steer
        val hl = hypot(a.hx, a.hy).let { if (it == 0f) 1f else it }
        a.hx /= hl; a.hy /= hl
    }

    private fun faceDir(a: Animal, hx: Float, hy: Float, dt: Float) {
        val hl = hypot(hx, hy).let { if (it == 0f) 1f else it }
        a.thx = hx / hl; a.thy = hy / hl
        steerHeading(a, dt, 2.6f)
    }

    private fun facePoint(a: Animal, x: Float, y: Float, dt: Float) =
        faceDir(a, x - a.x, (y - a.y) / 0.45f, dt)

    private fun rest(a: Animal, state: String, dt: Float) {
        a.state = state
        a.speedNow += (0f - a.speedNow) * min(1f, dt * 5f)
        steerHeading(a, dt, 2.6f)
    }

    private fun moveToward(
        a: Animal, x: Float, y: Float, dt: Float, speedK: Float, arriveR: Float
    ): Float {
        val dx = x - a.x
        val dyWorld = (y - a.y) / 0.45f
        val dist = hypot(dx, dyWorld)
        if (dist <= arriveR) {
            a.speedNow += (0f - a.speedNow) * min(1f, dt * 5f)
            return dist
        }
        a.state = "walk"
        var dhx = dx / dist; var dhy = dyWorld / dist
        val avoid = avoidProps(a, dhx, dhy)
        dhx = avoid[0]; dhy = avoid[1]
        val dl2 = hypot(dhx, dhy).let { if (it == 0f) 1f else it }
        a.thx = dhx / dl2; a.thy = dhy / dl2
        steerHeading(a, dt, if (speedK > 1.15f) 6.6f else 5.2f)
        val calm = if (reduced) 0.7f else 1f
        val ease = 0.45f + 0.55f * min(1f, dist / (baseW * 0.8f))
        val target = baseW * a.def.speed * 0.75f * calm *
            depthScale(a.y) * speedK * ease * envSpeedK()
        a.speedNow += (target - a.speedNow) * min(1f, dt * 3.5f)
        a.x += a.hx * a.speedNow * dt
        a.y += a.hy * a.speedNow * 0.45f * dt
        val margin = baseW * 0.16f
        a.x = a.x.coerceIn(margin, max(margin, W - margin))
        a.y = a.y.coerceIn(fieldTop, fieldBottom)
        a.walkPhase += dt * a.speedNow / max(30f, baseW * depthScale(a.y)) * 7.5f
        return dist
    }

    /**
     * Heading dibelokin ngelilingi collider objek (repulsi +
     * geser tangen), dipake event + jalan bebas. Titik
     * terdekat segmen pagar = x hewan diklem ke segmen, bkn
     * endpoint kiri (bug steering audit 1.16).
     */
    private fun avoidProps(a: Animal, dhx0: Float, dhy0: Float): FloatArray {
        var dhx = dhx0; var dhy = dhy0
        for (prop in fieldProps) for (col in prop.colliders) {
            val nearX = if (col.segment)
                a.x.coerceIn(min(col.x, col.x2), max(col.x, col.x2))
            else col.x
            val ox = a.x - nearX; val oy = (a.y - col.y) / 0.45f
            val od = hypot(ox, oy)
            val near = bodyRadius(a) + col.r + baseW * 0.22f
            if (od > 0.001f && od < near) {
                val push = (near - od) / near * 1.1f
                dhx += (ox / od) * push - (oy / od) * push * 0.55f
                dhy += (oy / od) * push + (ox / od) * push * 0.55f
            }
        }
        return floatArrayOf(dhx, dhy)
    }

    private fun controlAnimal(a: Animal, dt: Float) {
        val ev = evCur ?: return
        a.leanAmt = 0f; a.eyeK = 1f; a.lookUp = 0f
        val side = if (a.hx >= 0) 1f else -1f
        when (ev.type) {
            "picnic" -> {
                val ang = ev.angles[a.id] ?: 0f
                val rx = min(W * 0.36f, baseW * 1.15f)
                val sx = fx(0.5f) + cos(ang) * rx
                val sy = fy(0.52f) + sin(ang) * rx * 0.45f
                if (moveToward(a, sx, sy, dt, 0.95f, 14f) <= 14f) {
                    rest(a, "sit", dt)
                    facePoint(a, fx(0.5f), fy(0.52f), dt)
                }
            }
            "parade" -> {
                val idx = ev.order.indexOf(a.id)
                if (idx == 0) {
                    val px = fx(0.5f + 0.36f * cos(ev.angle))
                    val py = fy(0.52f + 0.36f * sin(ev.angle))
                    moveToward(a, px, py, dt, 0.85f, 8f)
                } else {
                    val ahead = byId(ev.order[idx - 1])
                    val spacing = baseW * 0.5f * depthScale(ahead.y)
                    moveToward(
                        a, ahead.x - ahead.hx * spacing,
                        ahead.y - ahead.hy * spacing * 0.45f, dt, 1.18f, 10f
                    )
                }
            }
            "chase" -> {
                val ci = ev.order.indexOf(a.id)
                if (ci == 0) {
                    val burst = if (ev.t < ev.burstUntil) 1.35f else 1.12f
                    if (moveToward(a, fx(ev.waypoint[0]), fy(ev.waypoint[1]), dt, burst, 16f) <= 16f) {
                        ev.waypoint = floatArrayOf(
                            0.12f + rnd.nextFloat() * 0.76f,
                            0.18f + rnd.nextFloat() * 0.68f
                        )
                    }
                } else {
                    val prey = byId(ev.order[ci - 1])
                    val speedK = when (a.id) {
                        "villager" -> 0.95f; "steve" -> 1.18f; else -> 1.12f
                    }
                    moveToward(a, prey.x, prey.y, dt, speedK, baseW * 0.3f)
                }
            }
            "nap" -> {
                val off = ev.slots[a.id] ?: floatArrayOf(0f, 0f)
                val nx = fx(ev.center[0]) + off[0] * baseW * 0.55f
                val ny = fy(ev.center[1]) + off[1] * baseW * 0.28f
                if (ev.t < ev.dur - 4.5f) {
                    if (moveToward(a, nx, ny, dt, 0.9f, 14f) <= 14f) {
                        rest(a, "sleep", dt)
                        faceDir(a, side * 0.8f, 0.35f, dt)
                    }
                } else {
                    rest(a, "sit", dt)
                    faceDir(a, side * 0.4f, 0.9f, dt)
                }
            }
            "chat", "greet" -> {
                val ang = ev.angles[a.id] ?: 0f
                val spacing = baseW * 0.42f
                // Sapa: 2,5 dtk terakhir jalan pisah keluar.
                val out = if (ev.type == "greet" &&
                    ev.t >= ev.dur - 2.5f
                ) baseW * 0.95f else spacing
                val sx = fx(ev.center[0]) + cos(ang) * out
                val sy = fy(ev.center[1]) + sin(ang) * out * 0.45f
                if (moveToward(a, sx, sy, dt, 0.95f, 14f) <= 14f) {
                    rest(a, "idle", dt)
                    facePoint(a, fx(ev.center[0]), fy(ev.center[1]), dt)
                    if (a.id == ev.speakerId) {
                        // Angguk kecil pas lg ngomong.
                        a.leanAmt = 0.10f *
                            sin((ev.t - ev.bubbleStart) * 5.2f)
                        a.lookUp = 0.25f
                    } else {
                        a.eyeK = 0.85f
                    }
                }
            }
            "story" -> {
                val ang = ev.angles[a.id] ?: 0f
                val rx = min(W * 0.3f, baseW * 0.62f)
                val sx = fx(ev.center[0]) + cos(ang) * rx
                val sy = fy(ev.center[1]) + sin(ang) * rx * 0.45f
                if (moveToward(a, sx, sy, dt, 0.95f, 14f) <= 14f) {
                    rest(a, "sit", dt)
                    facePoint(a, fx(ev.center[0]), fy(ev.center[1]), dt)
                    if (a.id == ev.speakerId) {
                        a.leanAmt = 0.10f *
                            sin((ev.t - ev.bubbleStart) * 5.2f)
                        a.lookUp = 0.25f
                    } else {
                        a.eyeK = 0.85f
                    }
                }
            }
            "joke" -> {
                val idx = ev.order.indexOf(a.id)
                // Performer berikutnya yg tampil di tengah;
                // dua lain di kiri-kanan agak depan, hadap dia.
                val curIdx = if (ev.t < 2.2f) 0 else
                    (ev.performerIdx + ev.order.size - 1) % ev.order.size
                val performer = byId(ev.order[curIdx])
                val isPerformer = a.id == performer.id
                val slot = when {
                    isPerformer || ev.t < 2.2f && idx == 0 ->
                        floatArrayOf(fx(ev.center[0]), fy(ev.center[1]))
                    idx == 1 || (idx == 0 && !isPerformer) ->
                        floatArrayOf(fx(ev.center[0]) - baseW * 0.72f,
                            fy(ev.center[1]) + baseW * 0.16f)
                    else -> floatArrayOf(fx(ev.center[0]) + baseW * 0.72f,
                        fy(ev.center[1]) + baseW * 0.16f)
                }
                if (moveToward(a, slot[0], slot[1], dt, 0.95f, 14f) <= 14f) {
                    rest(a, "idle", dt)
                    if (isPerformer) {
                        faceDir(a, side * 0.5f, 0.85f, dt)
                    } else {
                        facePoint(a, performer.x, performer.y, dt)
                        if (a.id in ev.laughIds) {
                            // Ketawa: mata nyipit + lean goyang;
                            // lompat kecilnya di updateAnimal.
                            a.eyeK = 0.35f
                            a.leanAmt = 0.14f * sin(ev.t * 9f + a.phase)
                            a.lookUp = 0.3f
                        }
                    }
                }
            }
            "race" -> {
                val laneY = fy(ev.lanes[a.id] ?: 0.5f)
                when {
                    ev.phase == "lineup" -> {
                        if (moveToward(a, fx(0.13f), laneY, dt, 1f, 12f) <= 12f) {
                            rest(a, "idle", dt)
                            faceDir(a, 1f, 0f, dt)
                        }
                    }
                    a.id !in ev.finished -> {
                        moveToward(a, fx(0.87f), laneY, dt, 1.28f * (ev.factor[a.id] ?: 1f), 8f)
                        if (a.x >= fx(0.85f)) {
                            ev.finished.add(a.id)
                            if (ev.winner == null) {
                                ev.winner = a.id
                                val moves = pleasant[a.id]!!
                                startTrick(a, moves[rnd.nextInt(moves.size)])
                            }
                        }
                    }
                    else -> {
                        rest(a, "sit", dt)
                        faceDir(a, side * 0.4f, 0.9f, dt)
                    }
                }
            }
        }
    }

    private fun updateAnimal(a: Animal, dt: Float) {
        // Event mini: non-peserta bebas persis kek ga ada
        // event (jalan/trick/graze/cuaca), peserta dikontrol.
        val controlled = inEvent(a)
        if (controlled && a.trick != null) {
            a.leanAmt = 0f; a.eyeK = 1f; a.lookUp = 0f
        }
        if (!controlled) {
            val gust = 0.55f + 0.45f * sin(env.clock * 1.7f + a.phase * 2f)
            a.leanAmt = 0.24f * weatherW("windy") * gust
            a.eyeK = 1f - 0.5f * weatherW("windy") * gust - 0.22f * precipW()
            a.lookUp = if (env.rainbow > 0) 0.85f else 0f
            if (a.id == "alex" && butterflyAlpha() > 0.4f &&
                (a.state == "idle" || a.state == "sit")
            ) a.lookUp = 0.7f
        }
        when {
            a.trick != null -> updateTrick(a, dt)
            controlled -> controlAnimal(a, dt)
            else -> {
                a.trickAt -= dt
                if (a.trickAt <= 0) {
                    val busy = animals.count { it.trick != null }
                    if ((a.state == "idle" || a.state == "sit") && busy < 2) {
                        randomTrick(a)
                    } else {
                        a.trickAt = 3f + rnd.nextFloat() * 5f
                    }
                }
                a.timer -= dt
                if (a.timer <= 0 && a.trick == null) pickState(a)
            }
        }

        val calm = if (reduced) 0.7f else 1f
        if (a.trick == null && !controlled && a.state == "walk") {
            val dx = a.tx - a.x
            val dyWorld = (a.ty - a.y) / 0.45f
            val dist = hypot(dx, dyWorld)
            if (dist < 14f) {
                a.speedNow = 0f
                pickState(a)
            } else {
                var dhx = dx / dist; var dhy = dyWorld / dist
                for (o in animals) {
                    if (o === a) continue
                    val ox = a.x - o.x; val oy = (a.y - o.y) / 0.45f
                    val od = hypot(ox, oy)
                    val near = baseW * depthScale(a.y) * 0.85f
                    if (od > 0.001f && od < near) {
                        val push = (near - od) / near * 0.8f
                        dhx += (ox / od) * push
                        dhy += (oy / od) * push
                    }
                }
                val avoid = avoidProps(a, dhx, dhy)
                dhx = avoid[0]; dhy = avoid[1]
                val dl = hypot(dhx, dhy).let { if (it == 0f) 1f else it }
                a.thx = dhx / dl; a.thy = dhy / dl
                steerHeading(a, dt, if (a.id == "alex") 6.8f else 5.2f)
                val baseSpeed = baseW * a.def.speed * 0.75f
                val ease = min(1f, dist / (baseW * 0.9f))
                val targetSpeed = baseSpeed * calm * depthScale(a.y) *
                    (0.55f + 0.45f * ease) * envSpeedK()
                a.speedNow += (targetSpeed - a.speedNow) * min(1f, dt * 3.5f)
                a.x += a.hx * a.speedNow * dt
                a.y += a.hy * a.speedNow * 0.45f * dt
                val margin = baseW * 0.16f
                a.x = a.x.coerceIn(margin, max(margin, W - margin))
                a.y = a.y.coerceIn(fieldTop, fieldBottom)
                a.walkPhase += dt * a.speedNow /
                    max(30f, baseW * depthScale(a.y)) * 7.5f
            }
        } else if (a.trick == null && !controlled) {
            a.speedNow += (0f - a.speedNow) * min(1f, dt * 5f)
            steerHeading(a, dt, 0.9f)
        }

        val sitTarget = when {
            a.trick != null -> 0f
            a.state == "sit" -> 1f
            a.state == "sleep" -> 0.85f
            else -> 0f
        }
        a.sitAmt += (sitTarget - a.sitAmt) * min(1f, dt * 2.6f)

        a.grazeAt -= dt
        if (a.grazeAt <= 0) {
            a.graze = if (!controlled && (a.state == "idle" || a.state == "sit") &&
                rnd.nextFloat() < 0.7f
            ) 1.6f + rnd.nextFloat() * 1.6f else 0f
            a.grazeAt = 3.5f + rnd.nextFloat() * 6f
        }
        if (a.graze > 0) a.graze -= dt

        val s = depthScale(a.y) * a.def.sizeK
        var hop = 0f
        if (a.trick == null && a.state == "walk" && a.speedNow > 6f) {
            hop = if (a.id == "alex") abs(sin(a.walkPhase)) * baseW * 0.10f
            else abs(cos(a.walkPhase)) * baseW * 0.016f
        }
        // Ketawa becanda: lompat kecil di tempat.
        val evNow = evCur
        if (evNow != null && evNow.type == "joke" &&
            a.id in evNow.laughIds && a.trick == null && !reduced
        ) {
            hop = max(hop, abs(sin(elapsed * 6.5f + a.phase)) *
                baseW * 0.035f)
        }
        a.lift = hop * s * if (reduced) 0.5f else 1f
    }

    // ---------- fisik badan + objek ----------
    private fun bodyRadius(a: Animal): Float =
        baseW * depthScale(a.y) * a.def.sizeK * 0.30f

    /**
     * Resolve tabrakan tiap langkah: hewan-hewan (tidur ga bs
     * digeser, duduk hampir ga, jalan saling dorong) + hewan-
     * objek Kota Berkabut (collider kaki, pagar segmen +
     * gerbang). Iterasi 3x biar rantai dorongan stabil, posisi
     * tetep di dlm ladang, ga ada teleport.
     */
    private fun resolveCollisions() {
        val bodies = animals.map {
            Physics.Body(it.x, it.y, bodyRadius(it),
                Physics.massFor(it.state, it.trick != null))
        }
        repeat(3) {
            for (i in animals.indices) for (j in i + 1 until animals.size) {
                Physics.resolvePair(bodies[i], bodies[j])
            }
            for (i in animals.indices) {
                for (prop in fieldProps) for (col in prop.colliders) {
                    if (col.segment) Physics.resolveSegment(
                        bodies[i], col.x, col.y, col.x2, col.y2, col.r)
                    else Physics.resolveCircle(bodies[i], col.x, col.y, col.r)
                }
            }
            val margin = baseW * 0.16f
            for (b in bodies) {
                b.x = b.x.coerceIn(margin, max(margin, W - margin))
                b.y = b.y.coerceIn(fieldTop, fieldBottom)
            }
        }
        animals.forEachIndexed { i, a -> a.x = bodies[i].x; a.y = bodies[i].y }
    }

    private fun updateFootprints(dt: Float) {
        if (!fx.footprints || !FieldCatalog.footprintsAllowed(currentField)) {
            if (footprints.isNotEmpty()) footprints.clear()
            return
        }
        for (a in animals) {
            val last = footprintAt[a.id] ?: 0f
            if (a.speedNow > 14f && env.clock - last > 0.34f) {
                footprintAt[a.id] = env.clock
                val s = depthScale(a.y) * a.def.sizeK
                footprints.add(Footprint(a.x, a.y + baseW * s * 0.02f,
                    baseW * s * 0.075f))
                if (footprints.size > 240) footprints.removeAt(0)
            }
        }
        footprints.removeAll { it.age += dt; it.age > 14f }
    }

    // ---------- render sprite: pace adaptif resep web ----------
    private var ppAccum = 1f
    private var elapsed = 0f

    private fun eyeOpen(a: Animal, dt: Float): Float {
        a.blinkAt -= dt
        if (a.blinkAt <= 0) {
            a.blinkT = 0.13f
            a.blinkAt = 2.3f + rnd.nextFloat() * 2.4f
        }
        if (a.blinkT > 0) {
            a.blinkT -= dt
            return 0.05f
        }
        return 1f
    }

    /** Laju render sprite pilihan pemilik (30/45/60, default 45). */
    var spriteFps: Int = FpsSetting.DEFAULT
        set(value) {
            field = FpsSetting.validate(value)
        }

    /** Jumlah render sprite beneran jalan, buat verifikasi laju. */
    @Volatile var spriteRenderCount: Long = 0
        private set

    // Render sprite mesin (SDF + supersampling 2x) itu kerja CPU
    // berat: di Mi 9T 5 hewan skala normal aja median frame 53ms,
    // pas zoom fokus semua hewan ikut skala gede jd 77ms median /
    // 150ms p90 (gfxinfo 2026-12-28, Slow UI thread, GPU cm
    // 6-8ms). Dulu render jalan di UI thread di dlm doFrame, jd
    // kamera ikut patah-patah. Skrng snapshot pose dihitung di UI
    // thread, raster-nya di thread latar; UI cm gambar bitmap
    // terakhir yg jadi. Klo render blm kelar pas jadwal berikutnya,
    // snapshot itu dilewati (pose terbaru yg dirender, dt
    // diakumulasi buat spring trick), bkn antri numpuk.
    private class RenderJob(
        val animal: Animal, val scale: Float, val fine: Int, val mode: Int,
        val t: Float, val yaw: Float, val sit: Float, val lean: Float,
        val headYaw: Float, val headPitch: Float, val eye: Float,
        val aux: Float, val dt: Float, val tricking: Boolean
    )

    private var renderThread: HandlerThread? = null
    private var renderHandler: Handler? = null
    @Volatile private var renderBusy = false
    private var pendingDt = 0f
    // Subjek zoom terakhir: tetep render skala zoom selama
    // zoom-out blm balik normal, biar ga tiba-tiba lunak.
    private var lastSubject: Animal? = null

    // Pace adaptif ladang + zoom (perintah pemilik 2026-12-28):
    // mulai kualitas penuh (fine nyala, sharp 1,0), biaya batch
    // lewat budget FPS -> fine mati dl, trus sharp turun sampe
    // lantai 0,65, upscale GPU. Subjek zoom skala 320 fine=1
    // yg ~65ms paling kebantu.
    private val pace = FieldPace()

    private fun ensureRenderHandler(): Handler {
        renderHandler?.let { return it }
        val thread = HandlerThread("pawfield-sprite-render")
        thread.start()
        renderThread = thread
        return Handler(thread.looper).also { renderHandler = it }
    }

    private fun runRenderJobs(jobs: List<RenderJob>, fps: Int) {
      try {
        val batchStartNs = System.nanoTime()
        for (job in jobs) {
            val a = job.animal
            a.buffer.clear()
            // Serialisasi sm render screen info: stage native
            // bersama, memcpy shim ga boleh balapan realloc.
            val packed = synchronized(Pitterpat) {
                Pitterpat.render(
                    a.def.idx, job.scale, job.fine, job.mode, job.t, job.yaw, job.sit,
                    job.lean, job.headYaw, job.headPitch, job.eye, job.aux,
                    job.dt, a.buffer
                )
            }
            if (packed != 0) {
                val w = packed shr 16
                val h = packed and 0xFFFF
                a.spriteSlot = (a.spriteSlot + 1) % a.spriteSlots.size
                var bmp = a.spriteSlots[a.spriteSlot]
                if (bmp == null || bmp.width != w || bmp.height != h) {
                    // Reconfigure pake ulang alokasi lama klo cukup:
                    // selama zoom ukuran bitmap berubah berkali-kali,
                    // alokasi baru tiap langkah = churn GC.
                    bmp = if (bmp != null && bmp.isMutable &&
                        bmp.allocationByteCount >= w * h * 4
                    ) {
                        bmp.reconfigure(w, h, Bitmap.Config.ARGB_8888)
                        bmp
                    } else {
                        Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
                    }
                    a.spriteSlots[a.spriteSlot] = bmp
                }
                a.buffer.position(0)
                bmp.copyPixelsFromBuffer(a.buffer)
                // Bitmap dimutasi tiap render: kasih tau HWUI biar
                // texture-nya di-upload ulang sebelum digambar, ga
                // nyajiin edge basi/pucat dr frame sebelumnya.
                bmp.prepareToDraw()
                a.sprite = bmp
            }
            // Drift cm nempel klo trick-nya masi yg sama.
            a.drift = if (job.tricking && a.trick?.mode == job.mode)
                synchronized(Pitterpat) { Pitterpat.drift(a.def.idx) }
            else 0f
        }
        // Biaya batch penuh buat pace: fine/sharp batch
        // berikutnya ngikutin budget FPS pilihan.
        pace.onBatch((System.nanoTime() - batchStartNs) / 1e6f, fps)
        spriteRenderCount++
      } finally {
        renderBusy = false
      }
    }

    private fun updatePets(t: Float, dt: Float) {
        ppAccum += dt
        pendingDt = min(pendingDt + dt, 0.12f)
        val interval = FpsSetting.intervalSeconds(spriteFps)
        if (ppAccum < interval || renderBusy) return
        ppAccum = min(ppAccum - interval, interval)
        val stepDt = pendingDt
        pendingDt = 0f
        val scale = max(52f, min(220f, baseW * 1.15f * min(density, 2f) / 2.5f))
        // Cm subjek fokus/teken yg render ngikutin zoom. Hewan lain
        // di viewport zoom itu latar: skala normal + upscale GPU,
        // bkn ikut raster 2,6x linear (6,8x pixel) semua berlima.
        val subject = focused ?: pressAnimal
            ?: if (camZoom > 1.05f) lastSubject else null
        if (subject != null) lastSubject = subject
        val jobs = ArrayList<RenderJob>(animals.size)
        for (a in animals) {
            var aux = 0f
            val mode = when {
                a.trick != null -> a.trick!!.mode
                a.state == "walk" && a.speedNow > 6f -> { aux = a.walkPhase; MODE_WALK }
                a.state == "sleep" -> MODE_SLEEP
                else -> MODE_IDLE
            }
            val headYaw = if (a.trick != null || a.state == "sleep") 0f
                else sin(t * 0.45f + a.phase) * if (a.lookUp > 0) 0.12f else 0.32f
            val headPitch = when {
                a.trick == null && a.lookUp > 0 && a.state != "sleep" -> 0.38f * a.lookUp
                a.trick == null && a.graze > 0 && a.state != "walk" && a.state != "sleep" -> -0.42f
                a.trick == null && a.state == "sit" -> 0.06f
                else -> 0f
            }
            val eye = if (a.trick == null && a.state == "sleep") 0.05f
                else eyeOpen(a, stepDt) * a.eyeK
            val cap = if (a.id == "cat") max(44f, scale * 0.72f) else scale
            val zoomK = if (a === subject) max(1f, camZoom) else 1f
            val destWidthPx = baseW * depthScale(a.y) * a.def.sizeK *
                density * zoomK
            val nominalScale = spriteRenderScale(
                destWidthPx, min(320f, cap * zoomK)
            )
            // Pace: sharp ngali skala nominal, dikuantisasi
            // langkah 6 biar bitmap ga resize tiap frame;
            // fine dr pace (mati klo batch lewat budget).
            val petScale = max(
                44f,
                (nominalScale * pace.sharp / 6f).roundToInt() * 6f
            )
            jobs.add(
                RenderJob(
                    a, petScale, if (pace.fine) 1 else 0,
                    mode, t + a.phase, atan2(-a.hy, a.hx),
                    a.sitAmt, if (mode == MODE_WALK) 0.06f else a.leanAmt,
                    headYaw, headPitch, eye, aux, stepDt, a.trick != null
                )
            )
        }
        renderBusy = true
        val fps = spriteFps
        ensureRenderHandler().post { runRenderJobs(jobs, fps) }
    }

    private var picnicBmp: Bitmap? = null
    private var picnicBmpRx = 0f
    private fun picnicBitmap(prx: Float): Bitmap {
        picnicBmp?.let { if (abs(picnicBmpRx - prx) < 2f) return it }
        val scale = max(1f, density)
        val bmp = Bitmap.createBitmap(
            max(2, (prx * 2f * scale).roundToInt()),
            max(2, (prx * 1.24f * scale).roundToInt()), Bitmap.Config.ARGB_8888)
        val bc = Canvas(bmp)
        bc.scale(scale, scale)
        FieldPaint.paintPicnicSpread(bc, prx, prx * 0.62f, prx)
        picnicBmp = bmp; picnicBmpRx = prx
        return bmp
    }

    // ---------- paint event ----------
    private fun paintEventGround(c: Canvas, ev: Event) {
        val t = ev.t
        if (ev.type == "picnic") {
            // Karpet persegi panjang penuh makanan, TANPA
            // keranjang. Muncul/hilang glitch port persis
            // Space: strobe 24 langkah/dtk bursty, slice robek
            // tinggi variabel + band dropout, ghost RGB split
            // siluet utuh, noise 5 warna, satu scan tear.
            // Hewan digambar sesudahnya, ga ikut glitch.
            // Reduced motion: fade polos 1,6 dtk.
            val pcx = fx(0.5f); val pcy = fy(0.52f)
            val prx = min(W * 0.3f, baseW * 0.92f)
            val glitch = if (reduced) 0f else Physics.glitchAmount(t, ev.dur)
            val alpha = envelope(t, ev.dur,
                if (reduced) 1.6f else 0.22f,
                if (reduced) 1.6f else 0.3f)
            val spread = picnicBitmap(prx)
            val dest = RectF(pcx - prx, pcy - prx * 0.62f,
                pcx + prx, pcy + prx * 0.62f)
            val rw = dest.width(); val rh = dest.height()
            if (glitch < 0.02f) {
                spritePaint.alpha = (alpha * 255).roundToInt()
                c.drawBitmap(spread, null, dest, spritePaint)
                spritePaint.alpha = 255
            } else {
                val step = (t * 24f).toInt()
                val k = glitch * (0.4f + 0.6f * hash(ev.seed * 1.3f + step * 1.71f))
                val flick = 1f - 0.4f * k * hash(ev.seed * 2.9f + step * 2.33f)
                val jx = (hash(ev.seed + step * 3.17f) - 0.5f) * 7f * k
                // RGB split: siluet merah + cyan ditarik pisah
                val split = 2f + 8f * k
                spritePaint.alpha = (alpha * 0.3f * k * 255).roundToInt()
                for ((tint, dx) in listOf(
                    Color.rgb(255, 42, 77) to jx - split,
                    Color.rgb(34, 211, 238) to jx + split)) {
                    spritePaint.colorFilter =
                        PorterDuffColorFilter(tint, PorterDuff.Mode.SRC_IN)
                    c.drawBitmap(spread, null,
                        RectF(dest.left + dx, dest.top,
                            dest.right + dx, dest.bottom), spritePaint)
                }
                spritePaint.colorFilter = null
                // slice horizontal robek, bbrp band dropout,
                // sesekali satu band robek jauh lbh parah
                var sy = 0f; var band = 0
                while (sy < rh) {
                    val bh = min(rh - sy, 3f +
                        hash(ev.seed + step * 7.1f + band * 13.7f) * rh * 0.1f)
                    val r1 = hash(ev.seed * 4.1f + step * 5.3f + band * 9.4f)
                    if (r1 > 0.16f * k) {
                        val dx = jx + (hash(ev.seed * 6.7f + step * 4.9f +
                            band * 3.3f) - 0.5f) * (6f + 30f * k) *
                            if (r1 > 0.86f) 2.4f else 1f
                        spritePaint.alpha = (alpha * flick *
                            (0.8f + 0.2f * hash(band * 7.7f + step)) * 255)
                            .roundToInt()
                        val srcTop = (sy / rh * spread.height).roundToInt()
                        val srcBot = ((sy + bh) / rh * spread.height)
                            .roundToInt().coerceAtLeast(srcTop + 1)
                        c.drawBitmap(spread,
                            android.graphics.Rect(0, srcTop, spread.width, srcBot),
                            RectF(dest.left + dx, dest.top + sy,
                                dest.right + dx, dest.top + sy + bh),
                            spritePaint)
                    }
                    sy += bh; band++
                }
                spritePaint.alpha = 255
                // noise flecks di seluruh karpet
                val cols = intArrayOf(Color.WHITE, Color.rgb(43, 43, 43),
                    Color.rgb(255, 42, 77), Color.rgb(34, 211, 238),
                    Color.rgb(246, 196, 83))
                val flecks = (52f * k).roundToInt()
                paint.style = Paint.Style.FILL
                for (i in 0 until flecks) {
                    val n1 = hash(ev.seed * 9.3f + step * 11.1f + i * 3.71f)
                    val n2 = hash(ev.seed * 5.7f + step * 6.3f + i * 7.13f)
                    val n3 = hash(ev.seed * 3.9f + step * 8.9f + i * 5.37f)
                    paint.color = cols[(n3 * cols.size).toInt()
                        .coerceIn(0, cols.size - 1)]
                    paint.alpha = (alpha * 0.55f * k * (0.3f + n3) * 255)
                        .roundToInt()
                    c.drawRect(dest.left + n1 * rw, dest.top + n2 * rh,
                        dest.left + n1 * rw + 2f + n2 * 18f * k,
                        dest.top + n2 * rh + 1f + n1 * 2.5f, paint)
                }
                // satu scan tear terang melintang
                if (hash(ev.seed + step * 1.93f) < 0.55f) {
                    paint.color = Color.WHITE
                    paint.alpha = (alpha * 0.35f * k * 255).roundToInt()
                    val tearY = dest.top +
                        hash(ev.seed * 7.7f + step * 2.71f) * rh
                    c.drawRect(dest.left + jx * 2f, tearY,
                        dest.left + jx * 2f + rw, tearY + 2f, paint)
                }
                paint.alpha = 255
            }
        } else if (ev.type == "race") {
            val laneAlpha = envelope(t, ev.dur, 1.2f, 1.2f)
            paint.style = Paint.Style.STROKE
            paint.strokeWidth = 2f
            paint.color = rgba(255, 255, 255, 0.55f * laneAlpha)
            paint.pathEffect = android.graphics.DashPathEffect(floatArrayOf(8f, 8f), 0f)
            for (a in animals) {
                val ly = fy(ev.lanes[a.id] ?: 0.5f) + baseW * 0.06f
                c.drawLine(fx(0.08f), ly, fx(0.92f), ly, paint)
            }
            paint.pathEffect = null
            paint.style = Paint.Style.FILL
            val bandX = fx(0.86f)
            val bandW = max(10f, baseW * 0.09f)
            val sq = bandW / 2f
            var row = 0
            while (row * sq < H) {
                for (col in 0 until 2) {
                    paint.color = if ((row + col) % 2 == 0)
                        rgba(255, 255, 255, 0.75f * laneAlpha)
                    else rgba(70, 90, 80, 0.55f * laneAlpha)
                    c.drawRect(bandX + col * sq, row * sq,
                        bandX + (col + 1) * sq, (row + 1) * sq, paint)
                }
                row++
            }
        }
        if (ev.type == "chase" || ev.type == "race") {
            // Debu kaki: kepulan feathered di belakang arah
            // lari, skala kedalaman, warna field, fade kecepatan.
            // (Elips krem solid lama kebaca shadow putih.)
            val dustColor = when (currentField) {
                "pantai" -> intArrayOf(232, 205, 160)
                "tandus" -> intArrayOf(170, 175, 170)
                "salju" -> intArrayOf(255, 255, 255)
                "danau" -> intArrayOf(210, 235, 250)
                else -> intArrayOf(190, 220, 175)
            }
            for (a in animals) {
                if (a.speedNow < 40f) continue
                val s = depthScale(a.y) * a.def.sizeK
                val strength = min(1f, (a.speedNow - 40f) / 90f)
                for (k in 0 until 3) {
                    val back = baseW * s * (0.2f + k * 0.16f)
                    val cx = a.x - a.hx * back
                    val cy = a.y - a.hy * back * 0.45f + 2f
                    val r = baseW * s * (0.09f + k * 0.035f) *
                        (0.8f + 0.2f * sin(elapsed * 9f + a.phase + k))
                    paint.shader = RadialGradient(cx, cy, r,
                        rgba(dustColor[0], dustColor[1], dustColor[2],
                            0.20f * strength * (1f - k * 0.28f)),
                        rgba(dustColor[0], dustColor[1], dustColor[2], 0f),
                        Shader.TileMode.CLAMP)
                    c.save(); c.translate(cx, cy); c.scale(1f, 0.42f)
                    c.translate(-cx, -cy)
                    c.drawCircle(cx, cy, r, paint)
                    c.restore()
                    paint.shader = null
                }
            }
        }
    }

    /**
     * Bubble chat event mini: rounded rect putih
     * semi-transparan + titik-titik (ngobrol/sapa/cerita)
     * atau hati kecil (ketawa becanda), di atas kepala
     * ngikut skala kedalaman, ekor kecil ke arah pet,
     * fade in/out per giliran. Sprite pet tingginya
     * ~0,74*dh dr y; bubble ditaruh di atas itu biar ga
     * nutup wajah.
     */
    private fun paintBubble(c: Canvas, a: Animal, alpha: Float, heart: Boolean) {
        if (alpha <= 0.01f) return
        val s = depthScale(a.y) * a.def.sizeK
        val bw = baseW * s * 0.34f
        val bh = bw * 0.62f
        val cx = a.x + baseW * s * 0.30f
        val bob = if (reduced) 0f else sin(elapsed * 2.6f + a.phase) * 2.5f
        val bottom = a.y - baseW * s * 0.78f + bob
        val rect = RectF(cx - bw / 2f, bottom - bh, cx + bw / 2f, bottom)
        val r = bh * 0.42f
        paint.style = Paint.Style.FILL
        paint.shader = null
        paint.color = rgba(255, 255, 255, 0.88f * alpha)
        c.drawRoundRect(rect, r, r, paint)
        // Ekor bubble ke bawah-kiri arah kepala pet.
        val tail = android.graphics.Path()
        tail.moveTo(cx - bw * 0.18f, bottom - 1f)
        tail.lineTo(cx - bw * 0.34f, bottom + bh * 0.34f)
        tail.lineTo(cx + bw * 0.02f, bottom - 1f)
        tail.close()
        c.drawPath(tail, paint)
        if (heart) {
            paint.color = rgba(232, 106, 146, alpha)
            val hr = bh * 0.20f
            val hy = rect.centerY() - hr * 0.35f
            c.drawCircle(cx - hr * 0.95f, hy, hr, paint)
            c.drawCircle(cx + hr * 0.95f, hy, hr, paint)
            val hp = android.graphics.Path()
            hp.moveTo(cx - hr * 1.85f, hy + hr * 0.35f)
            hp.lineTo(cx + hr * 1.85f, hy + hr * 0.35f)
            hp.lineTo(cx, hy + hr * 2.3f)
            hp.close()
            c.drawPath(hp, paint)
        } else {
            paint.color = rgba(90, 110, 96, 0.85f * alpha)
            val dr = bh * 0.11f
            for (i in -1..1) {
                // Titik nyala bergantian kek lg ngetik.
                val lit = ((elapsed * 2.2f).toInt() % 3) == i + 1
                paint.alpha = ((if (lit) 1f else 0.45f) * alpha * 255)
                    .roundToInt()
                c.drawCircle(cx + i * bw * 0.24f, rect.centerY(), dr, paint)
            }
        }
        paint.alpha = 255
    }

    private fun paintEventFront(c: Canvas, ev: Event) {
        if (ev.type in EventCatalog.MINI) {
            val segT = ev.t - ev.bubbleStart
            if (ev.bubbleDur > 0f && segT >= 0f && segT < ev.bubbleDur) {
                val alpha = envelope(segT, ev.bubbleDur, 0.25f, 0.35f)
                if (ev.type == "joke") {
                    for (id in ev.laughIds) {
                        paintBubble(c, byId(id), alpha, heart = true)
                    }
                } else {
                    ev.speakerId?.let {
                        paintBubble(c, byId(it), alpha, heart = false)
                    }
                }
            }
            return
        }
        if (ev.type != "nap") return
        val t = ev.t
        paint.textAlign = Paint.Align.CENTER
        paint.typeface = android.graphics.Typeface.create(
            android.graphics.Typeface.SANS_SERIF, android.graphics.Typeface.BOLD
        )
        for (a in animals) {
            if (a.state != "sleep" || a.trick != null) continue
            val s = depthScale(a.y) * a.def.sizeK
            for (z in 0 until 3) {
                val cycle = (t * 0.32f + a.phase + z / 3f) % 1f
                paint.color = hex("#6d8a76")
                paint.alpha = ((1 - cycle) * 0.75f * 255).roundToInt()
                paint.textSize = (11f + cycle * 11f) * max(0.7f, s)
                c.drawText(
                    "z",
                    a.x + baseW * s * 0.24f + cycle * 14f,
                    a.y - baseW * s * 0.62f - cycle * 34f, paint
                )
            }
        }
        paint.alpha = 255
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        if (W <= 0f) return
        canvas.save()
        canvas.scale(density, density)
        // Tracking camera: dunia digeser/diskala ke hewan
        // terfokus. Zoom 1 + pusat tengah = tampilan biasa.
        canvas.translate(W / 2f, H / 2f)
        canvas.scale(camZoom, camZoom)
        canvas.translate(-camCx, -camCy)
        backdrop?.let {
            canvas.drawBitmap(it, null, RectF(0f, 0f, W, H), spritePaint)
        }
        paintEnvGround(canvas)
        evCur?.let { paintEventGround(canvas, it) }
        // Shared paint: shadow + sprite must not inherit a leftover
        // alpha/shader from the environment/event passes above.
        paint.alpha = 255
        paint.shader = null
        // Hewan + objek tegak di-y-sort bareng: lewat belakang
        // tiang ketutup tiangnya, di depan nutupin tiang.
        val drawables = mutableListOf<Pair<Float, () -> Unit>>()
        for (prop in fieldProps) {
            drawables.add(prop.baseY to {
                canvas.drawBitmap(prop.bitmap, null,
                    RectF(prop.x, prop.y, prop.x + prop.w, prop.y + prop.h),
                    spritePaint)
            })
        }
        for (a in animals) drawables.add(a.y to { drawAnimal(canvas, a) })
        drawables.sortBy { it.first }
        for ((_, draw) in drawables) draw()
        evCur?.let { paintEventFront(canvas, it) }
        canvas.restore()
        // Lapisan depan lingkungan (tint waktu, hujan, kabut,
        // kunang-kunang) di ruang layar: ga ikut zoom kamera.
        canvas.save()
        canvas.scale(density, density)
        paintEnvFront(canvas)
        if (fx.grade) paintGrade(canvas)
        canvas.restore()
    }

    /** Vignette + color grade ngikutin jam (efek, default mati). */
    private fun paintGrade(c: Canvas) {
        val dark = envDarkness(); val golden = envGolden()
        val gradeColor = when {
            golden > 0.4f -> rgba(255, 170, 90, 0.13f * golden)
            dark > 0.4f -> rgba(50, 70, 140, 0.16f * dark)
            else -> rgba(255, 244, 200, 0.05f)
        }
        paint.color = gradeColor
        c.drawRect(0f, 0f, W, H, paint)
        paint.shader = RadialGradient(W / 2f, H / 2f, max(W, H) * 0.72f,
            rgba(20, 30, 26, 0f), rgba(20, 30, 26, 0.34f), Shader.TileMode.CLAMP)
        c.drawRect(0f, 0f, W, H, paint)
        paint.shader = null; paint.alpha = 255
    }

    private val thumbCache = mutableMapOf<String, Bitmap>()
    private val thumbRect = RectF()
    private fun reflectionThumb(a: Animal, src: Bitmap): Bitmap {
        // Bitmap thumb per hewan dipake ulang: isi ulang diskala
        // tiap frame, tanpa alokasi createScaledBitmap beruntun.
        val tw = max(2, src.width / 4); val th = max(2, src.height / 4)
        var thumb = thumbCache[a.id]
        if (thumb == null || thumb.width != tw || thumb.height != th) {
            val old = thumb
            thumb = Bitmap.createBitmap(tw, th, Bitmap.Config.ARGB_8888)
            thumbCache[a.id] = thumb
            old?.recycle()
        }
        val c = Canvas(thumb)
        thumbRect.set(0f, 0f, tw.toFloat(), th.toFloat())
        c.drawBitmap(src, null, thumbRect, spritePaint)
        thumb.prepareToDraw()
        return thumb
    }

    private fun drawAnimal(canvas: Canvas, a: Animal) {
        val s = depthScale(a.y) * a.def.sizeK
        val w = baseW * s
        val h = w * 2.35f / 2.5f
        // Squash & stretch (efek): langkah/trick/napas.
        var squashY = 1f; var squashX = 1f
        if (fx.squash && !reduced) {
            val amt = when {
                a.trick != null -> sin(elapsed * 7f + a.phase) * 0.045f
                a.state == "walk" && a.speedNow > 6f ->
                    sin(a.walkPhase * 2f) * 0.05f
                else -> sin(elapsed * 1.8f + a.phase) * 0.018f
            }
            squashY = 1f + amt; squashX = 1f - amt * 0.7f
        }
        val dw = w * squashX; val dh = h * squashY
        val shadowK = 1f - min(0.35f, a.lift / max(40f, baseW) * 1.6f)
        val shRx = w * 0.24f * shadowK
        val shRy = w * 0.068f * shadowK
        val shCy = a.y + h * 0.015f
        // Refleksi: Danau Cermin selalu, field lain toggle.
        // Pantai seluruh laut, fade in dr pinggiran, agak burik.
        val reflectionStrength = when {
            FieldCatalog.builtinReflection(currentField) -> 0.55f
            !fx.reflection -> 0f
            currentField == "pantai" -> 0.5f * Physics.beachReflectionStrength(
                a.y, FieldPaint.shoreY(a.x, W, H), H)
            currentField == "tandus" -> {
                // Zona genangan Space: elips rx unit, ry 0.3rx,
                // kekuatan (1.25-d)/1.25 di dlm d<1.25.
                val unit = min(W, H) * if (W > H) 0.85f else 1f
                var best = 0f
                for (pd in FieldPaint.FOG_PUDDLES) {
                    val rx = pd[2] * unit
                    val dx = (a.x - pd[0] * W) / rx
                    val dy = (a.y - pd[1] * H) / (rx * 0.3f)
                    val d = hypot(dx, dy)
                    if (d < 1.25f) best = max(best, (1.25f - d) / 1.25f)
                }
                0.45f * best
            }
            precipW() > 0.25f -> 0.4f * precipW()
            else -> 0f
        }
        val bmp0 = a.sprite
        if (reflectionStrength > 0.02f && bmp0 != null) {
            canvas.save()
            canvas.translate(a.x, a.y + h * 0.02f)
            canvas.scale(1f, -0.62f)
            spritePaint.alpha = (reflectionStrength * 255).roundToInt()
            if (currentField == "pantai") {
                // Burik: gambar lewat thumbnail kecil diperbesar,
                // dicache per sprite biar ga alokasi tiap frame.
                val thumb = reflectionThumb(a, bmp0)
                canvas.drawBitmap(thumb, null,
                    RectF(-dw / 2f, -dh * 0.74f - a.lift, dw / 2f,
                        -dh * 0.74f - a.lift + dh), spritePaint)
            } else {
                canvas.drawBitmap(bmp0, null,
                    RectF(-dw / 2f, -dh * 0.74f - a.lift, dw / 2f,
                        -dh * 0.74f - a.lift + dh), spritePaint)
            }
            spritePaint.alpha = 255
            canvas.restore()
        }
        canvas.save()
        canvas.translate(a.x, shCy)
        canvas.scale(1f, shRy / shRx)
        val shadowRgb = when (currentField) {
            "salju" -> intArrayOf(150, 185, 220)
            "pantai" -> intArrayOf(190, 150, 100)
            "tandus" -> intArrayOf(40, 48, 44)
            "danau" -> intArrayOf(70, 120, 170)
            else -> intArrayOf(61, 122, 74)
        }
        paint.shader = RadialGradient(
            0f, 0f, shRx,
            intArrayOf(rgba(shadowRgb[0], shadowRgb[1], shadowRgb[2], 0.26f),
                rgba(shadowRgb[0], shadowRgb[1], shadowRgb[2], 0.195f),
                rgba(shadowRgb[0], shadowRgb[1], shadowRgb[2], 0f)),
            floatArrayOf(0f, 0.65f, 1f), Shader.TileMode.CLAMP
        )
        canvas.drawCircle(0f, 0f, shRx, paint)
        paint.shader = null
        canvas.restore()
        val bmp = bmp0 ?: return
        fun snapWorldX(wx: Float): Float {
            val screenDp = (wx - camCx) * camZoom + W / 2f
            val snapped = (screenDp * density).roundToInt() / density
            return camCx + (snapped - W / 2f) / camZoom
        }
        fun snapWorldY(wy: Float): Float {
            val screenDp = (wy - camCy) * camZoom + H / 2f
            val snapped = (screenDp * density).roundToInt() / density
            return camCy + (snapped - H / 2f) / camZoom
        }
        val dest = RectF(
            snapWorldX(a.x - dw / 2f),
            snapWorldY(a.y - dh * 0.74f - a.lift),
            snapWorldX(a.x + dw / 2f),
            snapWorldY(a.y - dh * 0.74f - a.lift + dh)
        )
        // Rim light (efek): siluet tint digeser ke arah cahaya.
        if (fx.rim) {
            val dark = envDarkness(); val golden = envGolden()
            val rimColor = when {
                currentField == "tandus" -> Color.rgb(255, 226, 160)
                golden > 0.35f -> Color.rgb(255, 190, 110)
                dark > 0.5f -> Color.rgb(190, 210, 255)
                else -> Color.rgb(255, 244, 200)
            }
            val dirX = if (env.hour < 12f) -1f else 1f
            spritePaint.colorFilter = PorterDuffColorFilter(rimColor, PorterDuff.Mode.SRC_IN)
            spritePaint.alpha = 165
            canvas.drawBitmap(bmp, null,
                RectF(dest.left + dirX * dw * 0.035f, dest.top - dh * 0.02f,
                    dest.right + dirX * dw * 0.035f, dest.bottom - dh * 0.02f),
                spritePaint)
            spritePaint.colorFilter = null
            spritePaint.alpha = 255
        }
        canvas.drawBitmap(bmp, null, dest, spritePaint)
    }

    // ---------- sentuh: ketuk trick, teken lama fokus ----------
    // Spek pemilik 2026-12-28: ketuk singkat hewan = trick
    // langsung kek sblmnya. Teken lama 1 detik = kamera
    // zoom-in fokus ngikutin dia (selama ditahan zoom pelan
    // sbg tanda ngisi; lepas sblm 1 detik batal balik normal).
    // Pas fokus, pencet layar di mana aja = keluar zoom.
    // Tanpa toast.
    private var pressPointerId = MotionEvent.INVALID_POINTER_ID

    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                pressPointerId = event.getPointerId(0)
                if (focused != null) {
                    clearPetFocus()
                    return true
                }
                val world = FocusCamera.screenToWorld(
                    event.x / density, event.y / density,
                    camCx, camCy, W, H, camZoom
                )
                val px = world[0]
                val py = world[1]
                val order = animals.sortedByDescending { it.y }
                for (a in order) {
                    val s = depthScale(a.y) * a.def.sizeK
                    val w = baseW * s
                    val h = w * 2.35f / 2.5f
                    val cx = a.x
                    val cy = a.y - h * 0.34f - a.lift
                    if (hypot(px - cx, (py - cy) * 1.15f) < w * 0.38f) {
                        pressAnimal = a
                        pressStartElapsed = elapsed
                        pressDownX = event.x / density
                        pressDownY = event.y / density
                        break
                    }
                }
                return true
            }
            MotionEvent.ACTION_MOVE -> {
                val idx = event.findPointerIndex(pressPointerId)
                if (idx < 0) return true
                // Jari geser jauh dr titik teken = batalin tahan,
                // kamera balik halus ke normal.
                if (pressAnimal != null &&
                    hypot(
                        event.getX(idx) / density - pressDownX,
                        event.getY(idx) / density - pressDownY
                    ) > 56f
                ) {
                    pressAnimal = null
                }
                return true
            }
            MotionEvent.ACTION_POINTER_UP -> {
                if (event.getPointerId(event.actionIndex) == pressPointerId) {
                    pressAnimal = null
                    pressPointerId = MotionEvent.INVALID_POINTER_ID
                }
                return true
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                val a = pressAnimal
                pressAnimal = null
                pressPointerId = MotionEvent.INVALID_POINTER_ID
                if (a != null && focused == null &&
                    event.actionMasked == MotionEvent.ACTION_UP
                ) {
                    val held = elapsed - pressStartElapsed
                    when (FocusCamera.releaseAction(held)) {
                        FocusCamera.ReleaseAction.TRICK ->
                            if (evCur == null) {
                                randomTrick(a)
                                onPetTap?.invoke(a.id)
                            }
                        FocusCamera.ReleaseAction.COMMITTED -> {
                            // Lepas persis sesudah 1 detik sblm
                            // frame commit jalan: fokus tetep jadi.
                            focused = a
                            publishFocusInfo()
                        }
                        FocusCamera.ReleaseAction.CANCEL -> Unit
                    }
                    // CANCEL: ga ngapa-ngapain, kamera balik
                    // halus sendiri di updateCamera.
                }
                return true
            }
        }
        return super.onTouchEvent(event)
    }

    // ---------- loop ----------
    private var running = false
    private var lastNanos = 0L

    fun resume() {
        if (running) return
        running = true
        lastNanos = 0L
        Choreographer.getInstance().postFrameCallback(this)
    }

    fun pause() {
        running = false
        Choreographer.getInstance().removeFrameCallback(this)
    }

    override fun onDetachedFromWindow() {
        pause()
        renderThread?.quitSafely()
        renderThread = null
        renderHandler = null
        super.onDetachedFromWindow()
    }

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
        val steps = max(1, ceil(dt / (1f / 60f)).toInt())
        val stepDt = dt / steps
        repeat(steps) {
            updateEnv(stepDt)
            updateEvent(stepDt)
            for (a in animals) updateAnimal(a, stepDt)
            resolveCollisions()
            updateFootprints(stepDt)
        }
        updateCamera(dt)
        updatePets(elapsed, dt)
        invalidate()
    }

    /** Debug Event (menu pemilik): trigger/hentikan/status. */
    fun debugForceEvent(type: String) {
        if (type !in eventDurs) return
        for (a in animals) { a.trick = null; a.drift = 0f }
        startEvent(type)
    }

    fun debugStopEvent() { if (evCur != null) endEvent() }

    data class EventStatus(val type: String?, val remaining: Float, val nextIn: Float)
    fun eventStatus(): EventStatus = EventStatus(
        evCur?.type, evCur?.let { max(0f, it.dur - it.t) } ?: 0f, evNextIn)

    val eventTypes: List<Pair<String, String>> = EventCatalog.TYPES
    fun eventDuration(type: String): Float = eventDurs[type] ?: 0f

    fun debugSnapshot(): String {
        val head = "fps:$spriteFps renders:$spriteRenderCount " +
            "pace:${if (pace.fine) "fine" else "coarse"}/" +
            "${"%.2f".format(pace.sharp)} " +
            "focus:${focused?.id ?: "none"} zoom${"%.2f".format(camZoom)} " +
            "env:${env.season}/${env.weather}@${"%.1f".format(env.hour)}h " +
            "dark${"%.2f".format(envDarkness())} | event:" +
            (evCur?.let { "${it.type}@${"%.1f".format(it.t)}s" }
                ?: "none(next ${evNextIn.roundToInt()}s)") + " | "
        return head + animals.joinToString(" | ") { a ->
            "${a.id}:${a.trick?.let { "trick/${it.mode}" } ?: a.state} " +
                "(${a.x.roundToInt()},${a.y.roundToInt()}) spd ${a.speedNow.roundToInt()}"
        }
    }
}
