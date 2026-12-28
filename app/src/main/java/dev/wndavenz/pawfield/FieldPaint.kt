package dev.wndavenz.pawfield

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sin

/**
 * Painter 6 field katalog, port perilaku/visual Space Ladang
 * Hewan. Satu painter buat backdrop live + preview dialog,
 * jd preview selalu sama dgn field yg dipasang. Koordinat dp,
 * caller yg skala canvas (density / ukuran preview).
 * RNG seeded: tekstur sama tiap load/resize, ga reshuffle.
 */
object FieldPaint {

    class Collider(val x: Float, val y: Float, val r: Float,
                   val x2: Float = x, val y2: Float = y, val segment: Boolean = false)

    /** Objek tegak: sprite sendiri, di-y-sort bareng hewan. */
    class Prop(
        val baseY: Float, val bitmap: Bitmap,
        val x: Float, val y: Float, val w: Float, val h: Float,
        val colliders: List<Collider>
    )

    private class Rng(seedIn: Long) {
        private var seed = seedIn
        fun next(): Float {
            seed += 0x6D2B79F5L
            var t = (seed xor (seed ushr 15)) * (1L or seed)
            t = (t + ((t xor (t ushr 7)) * (61L or t))) xor t
            return ((t xor (t ushr 14)) and 0xFFFFFFFFL).toFloat() / 4294967296f
        }
        fun range(a: Float, b: Float) = a + next() * (b - a)
        fun pick(n: Int) = min(n - 1, (next() * n).toInt())
    }

    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    private fun hex(s: String) = Color.parseColor(s)
    private fun rgba(r: Int, g: Int, b: Int, a: Float) =
        Color.argb((a.coerceIn(0f, 1f) * 255).toInt(), r, g, b)

    private fun gradient(c: Canvas, w: Float, h: Float, colors: IntArray,
                         stops: FloatArray? = null) {
        paint.shader = LinearGradient(0f, 0f, 0f, h, colors, stops, Shader.TileMode.CLAMP)
        paint.style = Paint.Style.FILL
        c.drawRect(0f, 0f, w, h, paint)
        paint.shader = null
    }

    private fun softPatch(c: Canvas, x: Float, y: Float, rx: Float, ry: Float,
                          color: Int, alpha: Float) {
        if (rx <= 0f || ry <= 0f) return
        c.save(); c.translate(x, y); c.scale(1f, ry / rx); c.translate(-x, -y)
        paint.shader = RadialGradient(x, y, rx,
            Color.argb((alpha.coerceIn(0f, 1f) * 255).toInt(),
                Color.red(color), Color.green(color), Color.blue(color)),
            Color.argb(0, Color.red(color), Color.green(color), Color.blue(color)),
            Shader.TileMode.CLAMP)
        paint.style = Paint.Style.FILL
        c.drawCircle(x, y, rx, paint)
        paint.shader = null
        c.restore()
    }

    private fun ellipse(c: Canvas, cx: Float, cy: Float, rx: Float, ry: Float) {
        c.drawOval(RectF(cx - rx, cy - ry, cx + rx, cy + ry), paint)
    }

    fun paint(c: Canvas, w: Float, h: Float, fieldId: String,
              props: MutableList<Prop>? = null, density: Float = 1f) {
        if (w <= 0f || h <= 0f) return
        val rnd = Rng(987654321L)
        when (fieldId) {
            "pantai" -> paintBeach(c, w, h, rnd)
            "tandus" -> paintFogTown(c, w, h, rnd, props, density)
            "salju" -> paintSnow(c, w, h, rnd)
            "danau" -> paintLake(c, w, h, rnd)
            else -> paintGrass(c, w, h, rnd, fieldId == "bunga")
        }
        paint.alpha = 255; paint.shader = null; paint.style = Paint.Style.FILL
    }

    // ---------- rumput halus + padang bunga ----------
    private fun paintGrass(c: Canvas, w: Float, h: Float, rnd: Rng, flowers: Boolean) {
        if (flowers) gradient(c, w, h, intArrayOf(
            hex("#e6f7d2"), hex("#c6efb6"), hex("#a2ddac"), hex("#86cd97")),
            floatArrayOf(0f, 0.35f, 0.75f, 1f))
        else gradient(c, w, h, intArrayOf(
            hex("#d9f4c9"), hex("#b9e8b2"), hex("#93d39c"), hex("#7fc48c")),
            floatArrayOf(0f, 0.35f, 0.75f, 1f))
        val patchColors = if (flowers) intArrayOf(
            hex("#ffffff"), hex("#60ba76"), hex("#f9c5db"), hex("#ddd6fe"), hex("#fde6a8"))
        else intArrayOf(hex("#ffffff"), hex("#60ba76"), hex("#e6f6be"), hex("#46a068"))
        repeat(150) {
            val py = rnd.next().pow(1.3f) * h; val t = py / h
            val px = rnd.next() * w
            val rx = (24f + rnd.next() * 80f) * (0.35f + t)
            softPatch(c, px, py, rx, rx * (0.16f + 0.1f * t),
                patchColors[rnd.pick(patchColors.size)], 0.06f + 0.11f * t)
        }
        // grain halus
        val flecks = (w * h / 380f).toInt().coerceIn(0, 4000)
        repeat(flecks) {
            val fy = rnd.next().pow(1.2f) * h; val ft = fy / h
            paint.color = if (rnd.next() < 0.5f)
                rgba(238, 252, 214, 0.05f + 0.07f * ft)
            else rgba(66, 146, 92, 0.04f + 0.06f * ft)
            val fr = (0.8f + rnd.next() * 1.6f) * (0.5f + ft)
            ellipse(c, rnd.next() * w, fy, fr, fr * 0.45f)
        }
        // rumpun rumput pastel, kecil pucat jauh, jelas di depan
        val dark = arrayOf(intArrayOf(70, 148, 90), intArrayOf(84, 164, 102), intArrayOf(96, 178, 110))
        val light = arrayOf(intArrayOf(150, 214, 140), intArrayOf(176, 226, 152), intArrayOf(214, 246, 190))
        paint.style = Paint.Style.STROKE; paint.strokeCap = Paint.Cap.ROUND
        val path = Path()
        fun blade(x: Float, y: Float, len: Float, lean: Float, width: Float, alpha: Float) {
            val pal = if (rnd.next() < 0.55f) dark else light
            val col = pal[rnd.pick(3)]
            paint.color = rgba(col[0], col[1], col[2], alpha)
            paint.strokeWidth = width
            path.reset(); path.moveTo(x, y)
            path.quadTo(x + lean * 0.25f, y - len * 0.55f, x + lean, y - len)
            c.drawPath(path, paint)
        }
        val tufts = (w * h / 1100f).toInt().coerceIn(0, 1400)
        repeat(tufts) {
            val ty = rnd.next().pow(1.15f) * h; val tt = ty / h
            val tx = rnd.next() * w
            val drift = 0.5f + 0.5f * sin(tx * 0.004f + sin(ty * 0.0031f) * 2.2f) *
                cos(ty * 0.0026f + sin(tx * 0.0021f) * 1.7f)
            if (rnd.next() > 0.3f + 0.7f * drift) return@repeat
            val spread = 3f + 8f * tt
            paint.style = Paint.Style.FILL
            paint.color = rgba(58, 132, 84, 0.05f + 0.05f * tt)
            ellipse(c, tx, ty, spread * 0.9f, spread * 0.28f)
            paint.style = Paint.Style.STROKE
            repeat(4 + rnd.pick(4)) {
                val bx = tx + (rnd.next() - 0.5f) * spread * 2f
                val blen = (5f + 14f * tt) * (0.55f + 0.75f * rnd.next())
                blade(bx, ty + (rnd.next() - 0.5f) * 2.5f, blen,
                    (rnd.next() - 0.5f) * blen * 0.9f + (bx - tx) * 0.8f,
                    (0.9f + 1.4f * tt) * (0.7f + 0.6f * rnd.next()),
                    min(0.55f, (0.18f + 0.34f * tt) * (0.7f + 0.6f * rnd.next())))
            }
        }
        repeat((w * h / 420f).toInt().coerceIn(0, 3600)) {
            val sy = rnd.next().pow(1.2f) * h; val st = sy / h
            val slen = (3.5f + 9f * st) * (0.5f + 0.8f * rnd.next())
            blade(rnd.next() * w, sy, slen, (rnd.next() - 0.5f) * slen * 0.8f,
                (0.8f + 1.1f * st) * (0.7f + 0.6f * rnd.next()),
                min(0.42f, (0.13f + 0.26f * st) * (0.7f + 0.6f * rnd.next())))
        }
        paint.style = Paint.Style.FILL
        if (flowers) paintFlowers(c, w, h, rnd)
    }

    private fun paintFlowers(c: Canvas, w: Float, h: Float, rnd: Rng) {
        val sets = arrayOf(
            intArrayOf(hex("#f7a8c4"), hex("#fbcfe0")), intArrayOf(hex("#fde68a"), hex("#fef3c7")),
            intArrayOf(hex("#c4b5fd"), hex("#ddd6fe")), intArrayOf(hex("#ffffff"), hex("#fdf2f8")),
            intArrayOf(hex("#93c5fd"), hex("#bfdbfe")))
        val centers = intArrayOf(hex("#f6c453"), hex("#f59e6c"), hex("#fff3f6"))
        // rumpun bunga: titik kecil jauh, bunga utuh bertangkai depan
        repeat(90) {
            val cy = rnd.next().pow(1.1f) * h; val t = cy / h
            val cx = rnd.next() * w
            val set = sets[rnd.pick(sets.size)]
            repeat(5 + rnd.pick(7)) {
                val x = cx + (rnd.next() - 0.5f) * (26f + 70f * t)
                val y = cy + (rnd.next() - 0.5f) * (10f + 26f * t)
                val s = (1.6f + 5.5f * t) * (0.6f + rnd.next() * 0.8f)
                if (t > 0.45f) {
                    paint.style = Paint.Style.STROKE; paint.strokeCap = Paint.Cap.ROUND
                    paint.color = rgba(74, 150, 92, 0.35f + 0.3f * t)
                    paint.strokeWidth = 1f + t
                    c.drawLine(x, y + s * 1.8f, x + (rnd.next() - 0.5f) * s, y, paint)
                    paint.style = Paint.Style.FILL
                    paint.color = rgba(110, 190, 120, 0.4f + 0.3f * t)
                    ellipse(c, x + s * 0.42f, y + s * 0.78f, s * 0.42f, s * 0.18f)
                }
                paint.color = rgba(58, 132, 84, 0.08f + 0.08f * t)
                ellipse(c, x, y + s * 0.95f, s * 0.95f, s * 0.3f)
                for (p in 0 until 5) {
                    val ang = p * PI.toFloat() * 2f / 5f + rnd.next() * 0.3f
                    paint.color = set[p % 2]
                    paint.alpha = (150 + 105 * t).toInt().coerceIn(0, 255)
                    ellipse(c, x + cos(ang) * s * 0.58f, y + sin(ang) * s * 0.42f,
                        s * 0.52f, s * 0.4f)
                }
                paint.alpha = 255
                paint.color = centers[rnd.pick(centers.size)]
                c.drawCircle(x, y, max(0.7f, s * 0.34f), paint)
            }
        }
    }

    /** Garis pantai pantai (dp), dipake painter + refleksi. */
    fun shoreY(x: Float, w: Float, h: Float): Float =
        h * 0.27f + sin(x * 0.004f + 1.3f) * h * 0.016f +
            sin(x * 0.011f) * h * 0.006f

    private fun paintBeach(c: Canvas, w: Float, h: Float, rnd: Rng) {
        gradient(c, w, h, intArrayOf(
            hex("#f9e2ba"), hex("#fdeecb"), hex("#fbe4b9"), hex("#f5d5a1")),
            floatArrayOf(0f, 0.3f, 0.65f, 1f))
        repeat(70) {
            val py = rnd.next().pow(1.2f) * h; val t = py / h
            softPatch(c, rnd.next() * w, py, (26f + rnd.next() * 80f) * (0.35f + t),
                (26f + rnd.next() * 80f) * (0.35f + t) * 0.2f,
                if (rnd.next() < 0.5f) hex("#ffffff") else hex("#f3c98f"),
                0.06f + 0.1f * t)
        }
        // riak angin pasir + jejak dekor statis
        paint.style = Paint.Style.STROKE; paint.strokeCap = Paint.Cap.ROUND
        val path = Path()
        repeat(140) {
            val y = h * 0.38f + rnd.next().pow(1.3f) * h * 0.6f; val t = y / h
            val x = rnd.next() * w; val len = 14f + 46f * t * rnd.next()
            paint.color = if (rnd.next() < 0.5f) rgba(222, 184, 130, 0.16f + 0.2f * t)
                else rgba(255, 246, 220, 0.2f + 0.22f * t)
            paint.strokeWidth = 1.2f + t * 1.6f
            path.reset(); path.moveTo(x, y)
            path.quadTo(x + len * 0.5f, y - 3f - 4f * t, x + len, y)
            c.drawPath(path, paint)
        }
        paint.style = Paint.Style.FILL
        // pasir basah + sheen
        fun shoreBand(dyTop: Float, dyBot: Float, color: Int) {
            val p = Path()
            var x = 0f
            p.moveTo(0f, shoreY(0f, w, h) + dyTop)
            while (x <= w) { p.lineTo(x, shoreY(x, w, h) + dyTop); x += 8f }
            x = w
            while (x >= 0f) { p.lineTo(x, shoreY(x, w, h) + dyBot); x -= 8f }
            p.close()
            paint.color = color; c.drawPath(p, paint)
        }
        shoreBand(0f, h * 0.085f, rgba(214, 178, 128, 0.5f))
        shoreBand(h * 0.042f, h * 0.06f, rgba(255, 246, 220, 0.35f))
        // laut teal pastel
        val sea = Path()
        sea.moveTo(0f, 0f); sea.lineTo(w, 0f)
        var x = w
        while (x >= 0f) { sea.lineTo(x, shoreY(x, w, h)); x -= 8f }
        sea.lineTo(0f, shoreY(0f, w, h)); sea.close()
        c.save(); c.clipPath(sea)
        gradient(c, w, h * 0.3f, intArrayOf(hex("#79c9c6"), hex("#93dcd2"), hex("#c4f0df")),
            floatArrayOf(0f, 0.55f, 1f))
        repeat(60) { // kilau air
            val y = rnd.next() * h * 0.26f
            paint.color = rgba(255, 255, 255, 0.12f + rnd.next() * 0.25f)
            ellipse(c, rnd.next() * w, y, 4f + rnd.next() * 16f, 1.2f + rnd.next() * 2f)
        }
        c.restore()
        // buih ombak
        paint.style = Paint.Style.STROKE; paint.strokeCap = Paint.Cap.ROUND
        for (band in 0..2) {
            paint.color = rgba(255, 255, 255, 0.75f - band * 0.2f)
            paint.strokeWidth = 3.5f - band
            val p = Path(); var bx = 0f
            p.moveTo(0f, shoreY(0f, w, h) + band * h * 0.018f)
            while (bx <= w) {
                p.lineTo(bx, shoreY(bx, w, h) + band * h * 0.018f +
                    sin(bx * 0.05f + band) * 2f); bx += 8f
            }
            c.drawPath(p, paint)
        }
        paint.style = Paint.Style.FILL
        // kerang, bintang laut, rumput dune
        repeat(46) {
            val y = h * 0.4f + rnd.next().pow(1.2f) * h * 0.58f; val t = y / h
            val x = rnd.next() * w; val s = 2f + 6f * t
            when (rnd.pick(3)) {
                0 -> { paint.color = hex("#f7c3d4"); ellipse(c, x, y, s, s * 0.7f)
                    paint.color = rgba(255, 255, 255, 0.7f); ellipse(c, x, y, s * 0.55f, s * 0.38f) }
                1 -> { paint.color = hex("#f6a85c")
                    for (arm in 0 until 5) {
                        val ang = arm * PI.toFloat() * 2f / 5f - PI.toFloat() / 2f
                        ellipse(c, x + cos(ang) * s * 0.7f, y + sin(ang) * s * 0.5f, s * 0.42f, s * 0.3f)
                    }
                    c.drawCircle(x, y, s * 0.4f, paint) }
                else -> { paint.color = rgba(214, 178, 128, 0.5f); ellipse(c, x, y, s * 0.8f, s * 0.5f) }
            }
        }
        paint.style = Paint.Style.STROKE
        repeat(50) {
            val edge = if (rnd.next() < 0.5f) rnd.next() * w * 0.08f else w - rnd.next() * w * 0.08f
            val y = h * 0.45f + rnd.next() * h * 0.55f; val t = y / h
            paint.color = rgba(120, 170, 110, 0.35f + 0.3f * t)
            paint.strokeWidth = 1.2f + t
            val len = 8f + 16f * t
            c.drawLine(edge, y, edge + (rnd.next() - 0.5f) * len, y - len, paint)
        }
        paint.style = Paint.Style.FILL
    }

    private fun paintSnow(c: Canvas, w: Float, h: Float, rnd: Rng) {
        gradient(c, w, h, intArrayOf(hex("#f8fbff"), hex("#eef5fd"), hex("#dfecf8")),
            floatArrayOf(0f, 0.45f, 1f))
        repeat(46) { // gundukan lembut
            val py = rnd.next().pow(1.15f) * h; val t = py / h
            val rx = (30f + rnd.next() * 90f) * (0.4f + t)
            softPatch(c, rnd.next() * w, py, rx, rx * 0.3f, hex("#ffffff"), 0.35f)
            softPatch(c, rnd.next() * w, py + rx * 0.12f, rx * 0.8f, rx * 0.22f,
                hex("#c9ddef"), 0.16f)
        }
        repeat(180) { // kilau halus
            paint.color = rgba(255, 255, 255, 0.35f + rnd.next() * 0.5f)
            c.drawCircle(rnd.next() * w, rnd.next() * h, 0.8f + rnd.next() * 1.6f, paint)
        }
    }

    private fun paintLake(c: Canvas, w: Float, h: Float, rnd: Rng) {
        gradient(c, w, h, intArrayOf(
            hex("#d9eff9"), hex("#b7ddf4"), hex("#95c6ec"), hex("#80b0e0"), hex("#71a1d7")),
            floatArrayOf(0f, 0.18f, 0.45f, 0.75f, 1f))
        // pegunungan + pinus jauh di tepi atas + refleksi + mist
        fun ridge(baseY: Float, amp: Float, color: Int, flip: Boolean) {
            val p = Path(); p.moveTo(0f, baseY)
            var x = 0f
            while (x <= w) {
                val y = baseY + (if (flip) 1f else -1f) *
                    (sin(x * 0.008f + 1f) * 0.5f + sin(x * 0.021f) * 0.5f + 0.6f) * amp
                p.lineTo(x, y); x += 10f
            }
            p.lineTo(w, baseY); p.close()
            paint.color = color; c.drawPath(p, paint)
        }
        ridge(h * 0.16f, h * 0.07f, rgba(126, 160, 200, 0.55f), false)
        ridge(h * 0.16f, h * 0.05f, rgba(126, 160, 200, 0.28f), true)
        repeat(26) {
            val x = rnd.next() * w; val s = 5f + rnd.next() * 9f
            paint.color = rgba(84, 128, 120, 0.65f)
            val p = Path()
            p.moveTo(x, h * 0.16f - s * 2f); p.lineTo(x - s * 0.6f, h * 0.16f)
            p.lineTo(x + s * 0.6f, h * 0.16f); p.close(); c.drawPath(p, paint)
            paint.color = rgba(84, 128, 120, 0.3f)
            val q = Path()
            q.moveTo(x, h * 0.16f + s * 2f); q.lineTo(x - s * 0.6f, h * 0.16f)
            q.lineTo(x + s * 0.6f, h * 0.16f); q.close(); c.drawPath(q, paint)
        }
        softPatch(c, w / 2f, h * 0.17f, w * 0.7f, h * 0.035f, hex("#ffffff"), 0.4f)
        // awan terpantul
        repeat(16) {
            val y = rnd.next() * h; val rx = 30f + rnd.next() * 90f
            softPatch(c, rnd.next() * w, y, rx, rx * 0.22f, hex("#ffffff"),
                0.10f + rnd.next() * 0.14f)
        }
        // lily pad + lotus + reed sudut
        repeat(22) {
            val corner = rnd.next() < 0.6f
            val x = if (corner && rnd.next() < 0.5f) rnd.next() * w * 0.3f
                else if (corner) w - rnd.next() * w * 0.3f else rnd.next() * w
            val y = h * 0.35f + rnd.next().pow(1.2f) * h * 0.62f; val t = y / h
            val s = (5f + 13f * t) * (0.6f + rnd.next() * 0.7f)
            paint.color = rgba(94, 168, 120, 0.85f)
            ellipse(c, x, y, s, s * 0.55f)
            paint.color = rgba(140, 205, 155, 0.8f)
            ellipse(c, x - s * 0.2f, y - s * 0.12f, s * 0.6f, s * 0.32f)
            if (rnd.next() < 0.4f) {
                paint.color = hex("#f7a8c4")
                for (p in 0 until 5) {
                    val ang = p * PI.toFloat() * 2f / 5f
                    ellipse(c, x + cos(ang) * s * 0.3f, y - s * 0.25f + sin(ang) * s * 0.16f,
                        s * 0.28f, s * 0.2f)
                }
                paint.color = hex("#fde68a"); c.drawCircle(x, y - s * 0.25f, s * 0.18f, paint)
            }
        }
        paint.style = Paint.Style.STROKE; paint.strokeCap = Paint.Cap.ROUND
        repeat(36) {
            val x = if (rnd.next() < 0.5f) rnd.next() * w * 0.1f else w - rnd.next() * w * 0.1f
            val y = h * 0.5f + rnd.next() * h * 0.5f; val len = 14f + rnd.next() * 26f
            paint.color = rgba(84, 140, 110, 0.55f); paint.strokeWidth = 1.6f
            c.drawLine(x, y, x + (rnd.next() - 0.5f) * 8f, y - len, paint)
        }
        paint.style = Paint.Style.FILL
    }

    // ---------- Kota Berkabut ----------
    private fun paintFogTown(c: Canvas, w: Float, h: Float, rnd: Rng,
                             props: MutableList<Prop>?, density: Float) {
        gradient(c, w, h, intArrayOf(hex("#aeb6ac"), hex("#8d978e"), hex("#6e7a70"), hex("#525e55")),
            floatArrayOf(0f, 0.35f, 0.75f, 1f))
        val cx = w / 2f
        fun roadHalf(y: Float) = w * (0.07f + 0.24f * (y / h))
        // siluet gedung/menara air nyaris hilang
        paint.color = rgba(70, 82, 88, 0.35f)
        var bx = -10f
        while (bx < w) {
            val bw = 26f + rnd.next() * 44f; val bh = h * (0.08f + rnd.next() * 0.16f)
            c.drawRect(bx, h * 0.2f - bh, bx + bw, h * 0.2f, paint)
            bx += bw + 6f + rnd.next() * 18f
        }
        // parkiran kosong berulang dua sisi
        paint.style = Paint.Style.STROKE; paint.strokeWidth = 2f
        for (side in intArrayOf(-1, 1)) {
            var yy = h * 0.3f
            while (yy < h * 0.98f) {
                val rh = roadHalf(yy)
                val x0 = cx + side * (rh + w * 0.03f)
                val x1 = cx + side * (rh + w * 0.2f)
                paint.color = rgba(235, 238, 230, 0.28f)
                c.drawLine(x0, yy, x1, yy + h * 0.012f, paint)
                c.drawLine(x1, yy + h * 0.012f, x1, yy + h * 0.07f, paint)
                yy += h * 0.085f
            }
        }
        paint.style = Paint.Style.FILL
        // jalan aspal trapesium ditelan kabut
        val road = Path()
        road.moveTo(cx - roadHalf(0f), 0f); road.lineTo(cx + roadHalf(0f), 0f)
        road.lineTo(cx + roadHalf(h), h); road.lineTo(cx - roadHalf(h), h); road.close()
        c.save(); c.clipPath(road)
        gradient(c, w, h, intArrayOf(hex("#8b938c"), hex("#6d766e"), hex("#454f49")),
            floatArrayOf(0f, 0.4f, 1f))
        repeat(90) { // retakan + tambalan
            paint.color = rgba(40, 48, 44, 0.18f + rnd.next() * 0.2f)
            ellipse(c, cx + (rnd.next() - 0.5f) * roadHalf(h) * 1.6f,
                rnd.next() * h, 4f + rnd.next() * 22f, 2f + rnd.next() * 6f)
        }
        // garis tengah putus-putus aus
        var my = h * 0.06f
        while (my < h) {
            val segH = h * 0.035f * (0.4f + my / h)
            paint.color = rgba(240, 232, 190, 0.5f)
            val mw = 2f + 5f * (my / h)
            c.drawRect(cx - mw / 2f, my, cx + mw / 2f, my + segH, paint)
            my += segH * 2.2f
        }
        c.restore()
        // genangan mantulin lampu
        val puddles = listOf(
            floatArrayOf(0.3f, 0.62f), floatArrayOf(0.68f, 0.78f),
            floatArrayOf(0.45f, 0.42f), floatArrayOf(0.2f, 0.88f))
        for (p in puddles) {
            val px = p[0] * w; val py = p[1] * h; val rx = w * 0.09f * (0.5f + py / h)
            paint.color = rgba(150, 175, 190, 0.5f)
            ellipse(c, px, py, rx, rx * 0.3f)
            paint.color = rgba(255, 226, 160, 0.4f)
            ellipse(c, px, py, rx * 0.35f, rx * 0.12f)
        }
        // dinding kabut di tepi jauh
        softPatch(c, cx, h * 0.02f, w * 0.85f, h * 0.22f, hex("#e8edea"), 0.85f)
        softPatch(c, cx, h * 0.1f, w * 0.75f, h * 0.16f, hex("#dde5e1"), 0.6f)

        if (props == null) {
            // preview: objek digambar langsung tanpa sprite/collider
            drawFogProps(c, w, h, null, density)
        } else {
            drawFogProps(c, w, h, props, density)
        }
    }

    private fun makeProp(props: MutableList<Prop>?, baseY: Float,
                         x0: Float, y0: Float, x1: Float, y1: Float,
                         colliders: List<Collider>, density: Float,
                         draw: (Canvas) -> Unit, direct: Canvas?) {
        if (props == null) { direct?.let(draw); return }
        val pw = max(2, ((x1 - x0) * density).toInt())
        val ph = max(2, ((y1 - y0) * density).toInt())
        val bmp = Bitmap.createBitmap(pw, ph, Bitmap.Config.ARGB_8888)
        val pc = Canvas(bmp)
        pc.scale(density, density); pc.translate(-x0, -y0)
        draw(pc)
        props.add(Prop(baseY, bmp, x0, y0, x1 - x0, y1 - y0, colliders))
    }

    private fun drawFogProps(c: Canvas, w: Float, h: Float,
                             props: MutableList<Prop>?, density: Float) {
        val unit = min(w, h * 0.55f)
        // pagar rantai + gerbang di jalan (dua segmen)
        val fenceY = h * 0.34f; val fenceH = h * 0.055f
        val gateHalf = w * 0.13f
        makeProp(props, fenceY, 0f, fenceY - fenceH - 8f, w, fenceY + 6f,
            listOf(
                Collider(0f, fenceY, 5f, w / 2f - gateHalf, fenceY, true),
                Collider(w / 2f + gateHalf, fenceY, 5f, w, fenceY, true)
            ), density, { pc ->
                paint.style = Paint.Style.STROKE; paint.strokeWidth = 1.4f
                paint.color = rgba(120, 132, 136, 0.75f)
                var x = 0f
                while (x < w) {
                    if (x < w / 2f - gateHalf || x > w / 2f + gateHalf) {
                        pc.drawLine(x, fenceY - fenceH, x + 10f, fenceY, paint)
                        pc.drawLine(x + 10f, fenceY - fenceH, x, fenceY, paint)
                    }
                    x += 10f
                }
                paint.color = rgba(90, 100, 104, 0.9f); paint.strokeWidth = 3f
                pc.drawLine(0f, fenceY - fenceH, w / 2f - gateHalf, fenceY - fenceH, paint)
                pc.drawLine(w / 2f + gateHalf, fenceY - fenceH, w, fenceY - fenceH, paint)
                var px = 0f
                while (px <= w) {
                    if (px < w / 2f - gateHalf || px > w / 2f + gateHalf)
                        pc.drawLine(px, fenceY - fenceH - 4f, px, fenceY, paint)
                    px += w / 9f
                }
                // gagak di pagar
                paint.style = Paint.Style.FILL; paint.color = rgba(38, 42, 48, 0.95f)
                val crowX = w * 0.78f; val crowY = fenceY - fenceH - 6f
                ellipse(pc, crowX, crowY, 7f, 5f)
                pc.drawCircle(crowX + 6f, crowY - 4f, 3.6f, paint)
                val beak = Path()
                beak.moveTo(crowX + 9f, crowY - 4f); beak.lineTo(crowX + 15f, crowY - 2.5f)
                beak.lineTo(crowX + 9f, crowY - 1.5f); beak.close(); pc.drawPath(beak, paint)
                paint.style = Paint.Style.FILL
            }, c)
        // tiang lampu berderet nyala siang bolong
        val lampRows = listOf(
            floatArrayOf(0.30f, 0.46f), floatArrayOf(0.70f, 0.46f),
            floatArrayOf(0.16f, 0.68f), floatArrayOf(0.84f, 0.68f),
            floatArrayOf(0.24f, 0.92f), floatArrayOf(0.76f, 0.92f))
        for ((lxF, lyF) in lampRows) {
            val lx = lxF * w; val ly = lyF * h
            val s = unit * (0.16f + 0.22f * lyF)
            makeProp(props, ly, lx - s * 0.7f, ly - s * 1.85f, lx + s * 0.7f, ly + 4f,
                listOf(Collider(lx, ly, s * 0.16f)), density, { pc ->
                    softPatch(pc, lx, ly - s * 1.62f, s * 0.62f, s * 0.62f,
                        hex("#ffe9b0"), 0.55f)
                    paint.style = Paint.Style.STROKE; paint.strokeCap = Paint.Cap.ROUND
                    paint.color = rgba(52, 60, 62, 0.95f); paint.strokeWidth = s * 0.07f
                    pc.drawLine(lx, ly, lx, ly - s * 1.6f, paint)
                    val dir = if (lx < w / 2f) 1f else -1f
                    pc.drawLine(lx, ly - s * 1.6f, lx + dir * s * 0.42f, ly - s * 1.68f, paint)
                    paint.style = Paint.Style.FILL
                    paint.color = hex("#fff2c4")
                    ellipse(pc, lx + dir * s * 0.46f, ly - s * 1.66f, s * 0.14f, s * 0.1f)
                    paint.color = rgba(52, 60, 62, 0.9f)
                    ellipse(pc, lx, ly, s * 0.2f, s * 0.06f)
                }, c)
        }
        // ayunan kosong miring
        run {
            val sx = w * 0.18f; val sy = h * 0.82f; val s = unit * 0.3f
            makeProp(props, sy, sx - s * 0.75f, sy - s * 1.15f, sx + s * 0.75f, sy + 4f,
                listOf(Collider(sx - s * 0.5f, sy, s * 0.14f),
                    Collider(sx + s * 0.5f, sy, s * 0.14f)), density, { pc ->
                    paint.style = Paint.Style.STROKE; paint.strokeCap = Paint.Cap.ROUND
                    paint.color = rgba(96, 104, 108, 0.95f); paint.strokeWidth = s * 0.06f
                    pc.drawLine(sx - s * 0.62f, sy, sx - s * 0.45f, sy - s * 1.02f, paint)
                    pc.drawLine(sx - s * 0.3f, sy, sx - s * 0.45f, sy - s * 1.02f, paint)
                    pc.drawLine(sx + s * 0.62f, sy, sx + s * 0.45f, sy - s * 1.02f, paint)
                    pc.drawLine(sx + s * 0.3f, sy, sx + s * 0.45f, sy - s * 1.02f, paint)
                    pc.drawLine(sx - s * 0.52f, sy - s * 1.02f, sx + s * 0.52f, sy - s * 1.02f, paint)
                    paint.strokeWidth = s * 0.025f
                    pc.drawLine(sx - s * 0.18f, sy - s * 1.02f, sx - s * 0.1f, sy - s * 0.42f, paint)
                    pc.drawLine(sx + s * 0.18f, sy - s * 1.02f, sx + s * 0.26f, sy - s * 0.46f, paint)
                    paint.style = Paint.Style.FILL; paint.color = rgba(140, 90, 80, 0.95f)
                    pc.save(); pc.translate(sx + s * 0.08f, sy - s * 0.44f); pc.rotate(-6f)
                    pc.drawRect(-s * 0.24f, -s * 0.035f, s * 0.24f, s * 0.035f, paint)
                    pc.restore()
                }, c)
        }
        // kursi plastik sendirian
        run {
            val sx = w * 0.82f; val sy = h * 0.86f; val s = unit * 0.16f
            makeProp(props, sy, sx - s, sy - s * 1.7f, sx + s, sy + 4f,
                listOf(Collider(sx, sy, s * 0.55f)), density, { pc ->
                    paint.color = rgba(226, 230, 228, 0.96f)
                    pc.drawRoundRect(RectF(sx - s * 0.55f, sy - s * 1.55f,
                        sx + s * 0.55f, sy - s * 0.75f), s * 0.14f, s * 0.14f, paint)
                    pc.drawRoundRect(RectF(sx - s * 0.62f, sy - s * 0.78f,
                        sx + s * 0.62f, sy - s * 0.6f), s * 0.08f, s * 0.08f, paint)
                    paint.style = Paint.Style.STROKE; paint.strokeWidth = s * 0.12f
                    paint.color = rgba(205, 212, 210, 0.96f)
                    pc.drawLine(sx - s * 0.48f, sy - s * 0.62f, sx - s * 0.56f, sy, paint)
                    pc.drawLine(sx + s * 0.48f, sy - s * 0.62f, sx + s * 0.56f, sy, paint)
                    paint.style = Paint.Style.FILL
                }, c)
        }
        // papan tanda kosong berkarat
        run {
            val sx = w * 0.66f; val sy = h * 0.58f; val s = unit * 0.17f
            makeProp(props, sy, sx - s * 0.65f, sy - s * 1.45f, sx + s * 0.65f, sy + 4f,
                listOf(Collider(sx, sy, s * 0.18f)), density, { pc ->
                    paint.style = Paint.Style.STROKE; paint.strokeWidth = s * 0.08f
                    paint.color = rgba(90, 96, 98, 0.95f)
                    pc.drawLine(sx, sy, sx, sy - s * 0.8f, paint)
                    paint.style = Paint.Style.FILL
                    pc.save(); pc.translate(sx, sy - s * 1.05f); pc.rotate(3f)
                    paint.color = rgba(196, 200, 194, 0.97f)
                    pc.drawRoundRect(RectF(-s * 0.58f, -s * 0.36f, s * 0.58f, s * 0.36f),
                        s * 0.07f, s * 0.07f, paint)
                    paint.color = rgba(160, 104, 72, 0.55f)
                    ellipse(pc, -s * 0.3f, s * 0.14f, s * 0.2f, s * 0.1f)
                    ellipse(pc, s * 0.34f, -s * 0.16f, s * 0.14f, s * 0.08f)
                    pc.restore()
                }, c)
        }
        // cone lalu lintas x2 (satu tumbang)
        for ((cxF, cyF, fallen) in listOf(
            Triple(0.4f, 0.74f, false), Triple(0.58f, 0.95f, true))) {
            val sx = cxF * w; val sy = cyF * h; val s = unit * 0.11f
            makeProp(props, sy, sx - s * 0.7f, sy - s * 1.2f, sx + s * 0.9f, sy + 4f,
                listOf(Collider(sx, sy, s * 0.4f)), density, { pc ->
                    pc.save(); pc.translate(sx, sy)
                    if (fallen) pc.rotate(78f)
                    paint.color = rgba(232, 122, 74, 0.97f)
                    val p = Path()
                    p.moveTo(-s * 0.42f, 0f); p.lineTo(0f, -s * 1.05f)
                    p.lineTo(s * 0.42f, 0f); p.close(); pc.drawPath(p, paint)
                    paint.color = rgba(250, 248, 240, 0.95f)
                    pc.drawRect(-s * 0.26f, -s * 0.58f, s * 0.26f, -s * 0.38f, paint)
                    paint.color = rgba(200, 100, 62, 0.97f)
                    pc.drawRect(-s * 0.52f, -s * 0.08f, s * 0.52f, 0f, paint)
                    pc.restore()
                }, c)
        }
        // pohon mati x2
        for ((txF, tyF) in listOf(0.08f to 0.56f, 0.93f to 0.5f)) {
            val sx = txF * w; val sy = tyF * h; val s = unit * 0.34f
            makeProp(props, sy, sx - s * 0.7f, sy - s * 1.6f, sx + s * 0.7f, sy + 4f,
                listOf(Collider(sx, sy, s * 0.2f)), density, { pc ->
                    paint.style = Paint.Style.STROKE; paint.strokeCap = Paint.Cap.ROUND
                    paint.color = rgba(74, 70, 66, 0.95f)
                    paint.strokeWidth = s * 0.1f
                    pc.drawLine(sx, sy, sx + s * 0.08f, sy - s * 1.1f, paint)
                    paint.strokeWidth = s * 0.05f
                    pc.drawLine(sx + s * 0.05f, sy - s * 0.8f, sx - s * 0.45f, sy - s * 1.25f, paint)
                    pc.drawLine(sx + s * 0.07f, sy - s * 0.95f, sx + s * 0.5f, sy - s * 1.4f, paint)
                    pc.drawLine(sx + s * 0.08f, sy - s * 1.1f, sx - s * 0.12f, sy - s * 1.5f, paint)
                    paint.strokeWidth = s * 0.028f
                    pc.drawLine(sx - s * 0.45f, sy - s * 1.25f, sx - s * 0.62f, sy - s * 1.45f, paint)
                    pc.drawLine(sx + s * 0.5f, sy - s * 1.4f, sx + s * 0.66f, sy - s * 1.52f, paint)
                    paint.style = Paint.Style.FILL
                }, c)
        }
        // lampu foreground gede di tepi kiri bawah
        run {
            val sx = w * 0.045f; val sy = h * 1.02f; val s = unit * 0.55f
            makeProp(props, sy, 0f, sy - s * 1.9f, sx + s * 0.75f, sy,
                listOf(Collider(sx, h * 0.98f, s * 0.14f)), density, { pc ->
                    softPatch(pc, sx + s * 0.4f, sy - s * 1.72f, s * 0.55f, s * 0.55f,
                        hex("#ffe9b0"), 0.5f)
                    paint.style = Paint.Style.STROKE; paint.strokeCap = Paint.Cap.ROUND
                    paint.color = rgba(44, 52, 54, 0.97f); paint.strokeWidth = s * 0.06f
                    pc.drawLine(sx, sy, sx, sy - s * 1.7f, paint)
                    pc.drawLine(sx, sy - s * 1.7f, sx + s * 0.42f, sy - s * 1.78f, paint)
                    paint.style = Paint.Style.FILL; paint.color = hex("#fff2c4")
                    ellipse(pc, sx + s * 0.46f, sy - s * 1.76f, s * 0.13f, s * 0.09f)
                }, c)
        }
        paint.alpha = 255; paint.style = Paint.Style.FILL
    }

    /** Genangan Kota Berkabut (fraksi layar) buat refleksi. */
    val FOG_PUDDLES = listOf(
        floatArrayOf(0.3f, 0.62f), floatArrayOf(0.68f, 0.78f),
        floatArrayOf(0.45f, 0.42f), floatArrayOf(0.2f, 0.88f))

    // ---------- karpet picnic persegi panjang + makanan ----------
    fun paintPicnicSpread(c: Canvas, cx: Float, cy: Float, rx: Float) {
        val ry = rx * 0.62f
        val rect = RectF(cx - rx, cy - ry, cx + rx, cy + ry)
        c.save()
        val clip = Path()
        clip.addRoundRect(rect, 8f, 8f, Path.Direction.CW)
        c.clipPath(clip)
        val cellX = rx * 2f / 8f; val cellY = ry * 2f / 4f
        for (gx in 0 until 8) for (gy in 0 until 4) {
            paint.color = if ((gx + gy) % 2 == 0) hex("#fff6ea") else hex("#f3a8b8")
            c.drawRect(cx - rx + gx * cellX, cy - ry + gy * cellY,
                cx - rx + (gx + 1) * cellX + 1f, cy - ry + (gy + 1) * cellY + 1f, paint)
        }
        c.restore()
        paint.style = Paint.Style.STROKE; paint.strokeWidth = 2.5f
        paint.color = hex("#e58aa0")
        c.drawRoundRect(rect, 8f, 8f, paint)
        paint.style = Paint.Style.FILL
        val u = rx / 100f
        fun item(dx: Float, dy: Float, draw: (Float, Float) -> Unit) =
            draw(cx + dx * u, cy + dy * u * 0.62f)
        // pitcher lemonade + 2 gelas sedotan
        item(-52f, -18f) { x, y ->
            paint.color = rgba(253, 230, 138, 0.92f)
            c.drawRoundRect(RectF(x - 13f * u, y - 16f * u, x + 13f * u, y + 16f * u),
                6f * u, 6f * u, paint)
            paint.color = hex("#f6c453"); c.drawCircle(x, y - 16f * u, 6f * u, paint)
            paint.style = Paint.Style.STROKE; paint.strokeWidth = 3f * u
            paint.color = rgba(255, 255, 255, 0.85f)
            c.drawArc(RectF(x + 8f * u, y - 10f * u, x + 24f * u, y + 10f * u),
                -70f, 140f, false, paint)
            paint.style = Paint.Style.FILL
        }
        for ((dx, dy) in listOf(-24f to 6f, -70f to 16f)) item(dx, dy) { x, y ->
            paint.color = rgba(253, 230, 138, 0.9f)
            c.drawRoundRect(RectF(x - 6f * u, y - 8f * u, x + 6f * u, y + 10f * u),
                3f * u, 3f * u, paint)
            paint.style = Paint.Style.STROKE; paint.strokeWidth = 2.4f * u
            paint.color = hex("#f28ba8")
            c.drawLine(x + 2f * u, y - 6f * u, x + 8f * u, y - 18f * u, paint)
            paint.style = Paint.Style.FILL
        }
        // kue stroberi
        item(8f, -26f) { x, y ->
            paint.color = hex("#fff6ea")
            c.drawRoundRect(RectF(x - 20f * u, y - 6f * u, x + 20f * u, y + 14f * u),
                4f * u, 4f * u, paint)
            paint.color = hex("#f7a8c4")
            c.drawRoundRect(RectF(x - 20f * u, y - 14f * u, x + 20f * u, y - 2f * u),
                5f * u, 5f * u, paint)
            paint.color = hex("#e5484d")
            for (i in -1..1) c.drawCircle(x + i * 12f * u, y - 17f * u, 4.5f * u, paint)
        }
        // semangka
        item(52f, -8f) { x, y ->
            paint.color = hex("#3f9e63")
            c.drawArc(RectF(x - 18f * u, y - 14f * u, x + 18f * u, y + 18f * u),
                0f, 180f, true, paint)
            paint.color = hex("#f87171")
            c.drawArc(RectF(x - 14f * u, y - 11f * u, x + 14f * u, y + 14f * u),
                0f, 180f, true, paint)
            paint.color = hex("#374151")
            for (i in -2..2) c.drawCircle(x + i * 6f * u, y + 5f * u, 1.4f * u, paint)
        }
        // sandwich
        item(-8f, 22f) { x, y ->
            paint.color = hex("#f3d9ae")
            val p = Path()
            p.moveTo(x - 16f * u, y + 8f * u); p.lineTo(x + 16f * u, y + 8f * u)
            p.lineTo(x, y - 14f * u); p.close(); c.drawPath(p, paint)
            paint.color = hex("#a7d7a0")
            c.drawRect(x - 13f * u, y + 3f * u, x + 13f * u, y + 7f * u, paint)
        }
        // mangkuk buah
        item(38f, 28f) { x, y ->
            paint.color = hex("#93c5e8")
            c.drawArc(RectF(x - 17f * u, y - 8f * u, x + 17f * u, y + 16f * u),
                0f, 180f, true, paint)
            val fruit = intArrayOf(hex("#8b5cf6"), hex("#e5484d"), hex("#f59e6c"), hex("#a7d7a0"))
            for (i in 0 until 4)
                paint.color = fruit[i].also {
                    c.drawCircle(x + (i - 1.5f) * 8f * u, y - 6f * u, 5f * u, paint)
                }
        }
        // keju + crackers
        item(-48f, 38f) { x, y ->
            paint.color = hex("#f6c453")
            val p = Path()
            p.moveTo(x - 14f * u, y + 8f * u); p.lineTo(x + 14f * u, y + 8f * u)
            p.lineTo(x + 14f * u, y - 8f * u); p.close(); c.drawPath(p, paint)
            paint.color = rgba(217, 164, 65, 0.8f)
            c.drawCircle(x + 6f * u, y + 2f * u, 3f * u, paint)
            paint.color = hex("#e8c39a")
            for (i in 0 until 3)
                c.drawRoundRect(RectF(x + 16f * u + i * 4f * u, y - 2f * u + i * 3f * u,
                    x + 28f * u + i * 4f * u, y + 8f * u + i * 3f * u), 2f * u, 2f * u, paint)
        }
        // cupcake, juice box, termos, cookies
        item(72f, 34f) { x, y ->
            paint.color = hex("#f3a8b8")
            val p = Path()
            p.moveTo(x - 9f * u, y); p.lineTo(x + 9f * u, y)
            p.lineTo(x + 6f * u, y + 13f * u); p.lineTo(x - 6f * u, y + 13f * u)
            p.close(); c.drawPath(p, paint)
            paint.color = hex("#fff6ea"); c.drawCircle(x, y - 5f * u, 8f * u, paint)
            paint.color = hex("#e5484d"); c.drawCircle(x, y - 13f * u, 3.4f * u, paint)
        }
        item(78f, -34f) { x, y ->
            paint.color = hex("#f6a85c")
            c.drawRoundRect(RectF(x - 8f * u, y - 12f * u, x + 8f * u, y + 14f * u),
                3f * u, 3f * u, paint)
            paint.color = hex("#fff6ea"); c.drawCircle(x, y + 2f * u, 4.5f * u, paint)
            paint.style = Paint.Style.STROKE; paint.strokeWidth = 2.2f * u
            paint.color = hex("#e5484d")
            c.drawLine(x + 2f * u, y - 10f * u, x + 9f * u, y - 20f * u, paint)
            paint.style = Paint.Style.FILL
        }
        item(-78f, -34f) { x, y ->
            paint.color = hex("#7fc8bc")
            c.drawRoundRect(RectF(x - 8f * u, y - 14f * u, x + 8f * u, y + 16f * u),
                5f * u, 5f * u, paint)
            paint.color = hex("#5aa89c")
            c.drawRoundRect(RectF(x - 8f * u, y - 14f * u, x + 8f * u, y - 6f * u),
                4f * u, 4f * u, paint)
        }
        item(8f, 48f) { x, y ->
            paint.color = hex("#d9a05b")
            for (i in 0 until 3) c.drawCircle(x + (i - 1) * 11f * u, y, 7f * u, paint)
            paint.color = hex("#7c4a21")
            for (i in 0 until 6)
                c.drawCircle(x - 14f * u + i * 5.5f * u, y + (i % 2) * 5f * u - 2f * u,
                    1.5f * u, paint)
        }
        paint.alpha = 255
    }
}
