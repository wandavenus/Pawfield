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
        val colliders: List<Collider>, val fogWash: Boolean = true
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
    // Port persis paintBarren Space Ladang Hewan: angka, posisi,
    // palet, dan urutan gambar sama. unit = min(w,h) (landscape
    // 0.85x), jalan trapesium roadHalf 0.085w -> 0.34w, lampu
    // 4 baris fy 0.09/0.2/0.36/0.58 s=unit*(0.1+fy*0.34) tiang
    // setinggi s, kepala kecil + halo gede. Objek tegak sprite
    // sendiri di-y-sort bareng hewan + collider di kaki; bayangan
    // tanah tetep di backdrop. Dinding kabut + vignette dicuci
    // balik ke sprite prop (source-atop) biar yg jauh ikut
    // tenggelam, lampu foreground di depan kabut (fogWash off).
    private fun paintFogTown(c: Canvas, w: Float, h: Float, rnd: Rng,
                             props: MutableList<Prop>?, density: Float) {
        val unit = min(w, h) * if (w > h) 0.85f else 1f
        val cx = w / 2f
        fun roadHalf(y: Float) =
            w * 0.085f + (w * 0.34f - w * 0.085f) * (y / h).coerceIn(0f, 1f)
        fun shade(x: Float, y: Float, s: Float, alpha: Float) {
            paint.style = Paint.Style.FILL; paint.shader = null
            paint.color = rgba(30, 38, 36, alpha)
            ellipse(c, x, y, s, s * 0.28f)
        }
        val made = mutableListOf<Prop>()
        fun prop(baseY: Float, x0: Float, y0: Float, x1: Float, y1: Float,
                 colliders: List<Collider>, fogWash: Boolean = true,
                 draw: (Canvas) -> Unit) {
            if (props == null) { draw(c); return }
            val before = props.size
            makeProp(props, baseY, x0, y0, x1, y1, colliders, density,
                draw, null, fogWash)
            if (props.size > before) made.add(props.last())
        }
        fun linGrad(y0: Float, y1: Float, colors: IntArray, stops: FloatArray) {
            paint.shader = LinearGradient(0f, y0, 0f, y1, colors, stops,
                Shader.TileMode.CLAMP)
            paint.style = Paint.Style.FILL
        }
        fun radGrad(x: Float, y: Float, r: Float, colors: IntArray,
                    stops: FloatArray? = null) {
            paint.shader = RadialGradient(x, y, max(r, 0.01f), colors, stops,
                Shader.TileMode.CLAMP)
            paint.style = Paint.Style.FILL
        }
        fun rotEllipse(g: Canvas, x: Float, y: Float, rx: Float, ry: Float,
                       rotDeg: Float) {
            g.save(); g.translate(x, y); g.rotate(rotDeg)
            ellipse(g, 0f, 0f, rx, ry); g.restore()
        }
        paint.strokeCap = Paint.Cap.ROUND; paint.strokeJoin = Paint.Join.ROUND

        // beton dingin: pucat berkabut jauh, kelabu-hijau muram dekat
        linGrad(0f, h, intArrayOf(hex("#c9cfc9"), hex("#a7aea6"),
            hex("#7e887f"), hex("#57625a")), floatArrayOf(0f, 0.35f, 0.75f, 1f))
        c.drawRect(0f, 0f, w, h, paint); paint.shader = null
        // noda lembap + karat merembes
        val patchColors = arrayOf(
            intArrayOf(88, 102, 96), intArrayOf(140, 110, 88),
            intArrayOf(70, 80, 78), intArrayOf(196, 200, 192))
        repeat(120) {
            val py = rnd.next().pow(1.2f) * h; val t = py / h
            val px = rnd.next() * w
            val rx = (26f + rnd.next() * 90f) * (0.35f + t)
            val col = patchColors[rnd.pick(4)]
            softPatch(c, px, py, rx, rx * (0.16f + 0.1f * t),
                Color.rgb(col[0], col[1], col[2]), 0.06f + 0.1f * t)
        }
        // sambungan slab beton: grid liminal konvergen ke kabut
        paint.style = Paint.Style.STROKE
        paint.color = rgba(52, 62, 58, 0.28f)
        for (fy in floatArrayOf(0.07f, 0.14f, 0.23f, 0.34f, 0.47f, 0.62f, 0.79f, 0.95f)) {
            paint.strokeWidth = 0.8f + fy * 1.6f
            c.drawLine(0f, h * fy, w, h * fy, paint)
        }
        paint.strokeWidth = 1.1f
        for (vi in -4..4) {
            if (vi == 0) continue
            c.drawLine(cx + vi * w * 0.062f, 0f, cx + vi * w * 0.21f, h, paint)
        }
        // grit + debu abu ngendap
        paint.style = Paint.Style.FILL
        val flecks = (w * h / 380f).toInt().coerceIn(0, 4000)
        repeat(flecks) {
            val fy = rnd.next().pow(1.15f) * h; val ft = fy / h
            val fr = (0.8f + rnd.next() * 1.6f) * (0.5f + ft)
            paint.color = if (rnd.next() < 0.55f)
                rgba(226, 230, 224, 0.05f + 0.08f * ft)
            else rgba(44, 54, 50, 0.05f + 0.08f * ft)
            rotEllipse(c, rnd.next() * w, fy, fr, fr * 0.45f,
                (rnd.next() * 0.8f - 0.4f) * 57.2958f)
        }
        // petak parkir pudar dua sisi, kosong berulang
        paint.style = Paint.Style.STROKE
        paint.color = rgba(232, 234, 226, 0.30f)
        for (fy in floatArrayOf(0.40f, 0.52f, 0.66f, 0.82f)) {
            val yy = h * fy; val rh = roadHalf(yy)
            paint.strokeWidth = 1f + fy * 2.2f
            for (side in intArrayOf(-1, 1)) {
                val xIn = cx + side * (rh + w * 0.035f)
                val xOut = cx + side * (rh + w * 0.20f)
                c.drawLine(xIn, yy, xOut, yy + h * 0.012f, paint)
                c.drawLine(xOut, yy + h * 0.012f,
                    xOut + side * w * 0.012f, yy + h * (0.05f + fy * 0.05f), paint)
            }
        }
        paint.style = Paint.Style.FILL
        // jalan aspal trapesium lenyap ke kabut
        val road = Path()
        road.moveTo(cx - roadHalf(0f), 0f); road.lineTo(cx + roadHalf(0f), 0f)
        road.lineTo(cx + roadHalf(h), h); road.lineTo(cx - roadHalf(h), h)
        road.close()
        linGrad(0f, h, intArrayOf(hex("#8b938c"), hex("#6d766e"), hex("#454f49")),
            floatArrayOf(0f, 0.4f, 1f))
        c.drawPath(road, paint); paint.shader = null
        // garis tepi aus menirus ngikutin jalan
        paint.color = rgba(230, 232, 224, 0.42f)
        for (side in intArrayOf(-1, 1)) {
            val p = Path()
            p.moveTo(cx + side * (roadHalf(0f) - w * 0.006f), 0f)
            p.lineTo(cx + side * roadHalf(0f), 0f)
            p.lineTo(cx + side * roadHalf(h), h)
            p.lineTo(cx + side * (roadHalf(h) - w * 0.018f), h)
            p.close(); c.drawPath(p, paint)
        }
        // marka tengah putus-putus mengecil ke kabut, cat pudar
        for (di in 0 until 9) {
            val dt = (di / 9f).pow(1.55f)
            val dy = h * (0.015f + dt * 0.97f)
            val dLen = h * (0.012f + dt * 0.075f)
            val dWid = w * (0.004f + dt * 0.016f)
            paint.color = rgba(198, 172, 102, 0.28f + dt * 0.3f)
            val p = Path()
            p.moveTo(cx - dWid * 0.32f, dy); p.lineTo(cx + dWid * 0.32f, dy)
            p.lineTo(cx + dWid * 0.5f, dy + dLen)
            p.lineTo(cx - dWid * 0.5f, dy + dLen)
            p.close(); c.drawPath(p, paint)
        }
        // retakan merayap di aspal
        paint.style = Paint.Style.STROKE
        repeat(16) {
            val ky = rnd.next().pow(1.05f) * h; val kt = ky / h
            var px = rnd.next() * w; var py = ky
            var ang = rnd.next() * PI.toFloat() * 2f
            val len = (18f + 60f * kt) * (0.6f + rnd.next() * 0.8f)
            paint.color = rgba(34, 42, 40, 0.22f + 0.3f * kt)
            paint.strokeWidth = 0.8f + 1.5f * kt
            val p = Path(); p.moveTo(px, py)
            val steps = 4 + rnd.pick(3)
            repeat(steps) {
                ang += (rnd.next() - 0.5f) * 0.9f
                px += cos(ang) * len / steps
                py += sin(ang) * len / steps * 0.45f
                p.lineTo(px, py)
            }
            c.drawPath(p, paint)
        }
        paint.style = Paint.Style.FILL
        // lubang jalan gelap lembap
        repeat(4) {
            val phy = h * (0.3f + rnd.next() * 0.68f); val pht = phy / h
            val phx = cx + (rnd.next() - 0.5f) * roadHalf(phy) * 1.5f
            val phr = (5f + 15f * pht) * (0.6f + rnd.next() * 0.7f)
            paint.color = rgba(38, 46, 44, 0.38f)
            ellipse(c, phx, phy, phr, phr * 0.36f)
            paint.style = Paint.Style.STROKE; paint.strokeWidth = 1.2f
            paint.color = rgba(210, 216, 208, 0.22f)
            c.drawArc(RectF(phx - phr, phy - phr * 0.36f, phx + phr,
                phy + phr * 0.36f), 189f, 144f, false, paint)
            paint.style = Paint.Style.FILL
        }
        // genangan nampung langit kelabu + pantulan lampu
        fun puddle(x: Float, y: Float, rx: Float) {
            val ry = rx * 0.3f
            radGrad(x - rx * 0.3f, y - ry * 0.5f, rx,
                intArrayOf(hex("#aebbb6"), hex("#77857f"), hex("#55635c")),
                floatArrayOf(0f, 0.55f, 1f))
            ellipse(c, x, y, rx, ry); paint.shader = null
            paint.color = rgba(244, 248, 244, 0.4f)
            rotEllipse(c, x - rx * 0.4f, y - ry * 0.4f, rx * 0.24f, ry * 0.2f, -14.3f)
            paint.style = Paint.Style.STROKE
            paint.color = rgba(240, 186, 110, 0.4f)
            paint.strokeWidth = max(1.6f, rx * 0.07f)
            val p = Path()
            p.moveTo(x + rx * 0.34f, y - ry * 0.75f)
            p.quadTo(x + rx * 0.26f, y, x + rx * 0.38f, y + ry * 0.8f)
            c.drawPath(p, paint)
            paint.style = Paint.Style.FILL
        }
        puddle(cx + roadHalf(h * 0.74f) * 0.42f, h * 0.74f, unit * 0.15f)
        puddle(w * 0.15f, h * 0.66f, unit * 0.1f)
        puddle(cx - roadHalf(h * 0.46f) * 0.4f, h * 0.46f, unit * 0.075f)
        // siluet jauh nyaris ga ada: gedung rendah, menara air, menara lonceng
        paint.color = rgba(88, 102, 98, 0.7f)
        c.drawRect(w * 0.02f, h * 0.045f, w * 0.19f, h * 0.175f, paint)
        c.drawRect(w * 0.22f, h * 0.075f, w * 0.33f, h * 0.175f, paint)
        c.drawRect(w * 0.68f, h * 0.06f, w * 0.83f, h * 0.175f, paint)
        c.drawRect(w * 0.86f, h * 0.09f, w * 0.98f, h * 0.175f, paint)
        paint.color = rgba(52, 64, 62, 0.4f)
        repeat(26) {
            val wx = w * (0.03f + rnd.next() * 0.94f)
            val wy = h * (0.055f + rnd.next() * 0.1f)
            c.drawRect(wx, wy, wx + max(2f, w * 0.012f),
                wy + max(2.5f, h * 0.014f), paint)
        }
        paint.color = rgba(96, 110, 106, 0.55f)
        val wtx = w * 0.6f; val wty = h * 0.028f
        ellipse(c, wtx, wty, w * 0.045f, h * 0.02f)
        c.drawRect(wtx - w * 0.045f, wty, wtx + w * 0.045f, wty + h * 0.026f, paint)
        paint.style = Paint.Style.STROKE
        paint.strokeWidth = max(1.4f, w * 0.005f)
        for (off in floatArrayOf(-0.036f, -0.012f, 0.012f, 0.036f))
            c.drawLine(wtx + w * off, wty + h * 0.05f,
                wtx + w * off * 1.5f, h * 0.175f, paint)
        paint.style = Paint.Style.FILL
        paint.color = rgba(96, 110, 106, 0.5f)
        val steeple = Path()
        steeple.moveTo(w * 0.375f, h * 0.175f)
        steeple.lineTo(w * 0.395f, h * 0.03f)
        steeple.lineTo(w * 0.415f, h * 0.175f)
        steeple.close(); c.drawPath(steeple, paint)

        // pohon gundul kelabu-hitam di belakang garis pagar
        fun branch(g: Canvas, x: Float, y: Float, ang: Float, len: Float,
                   width: Float, depth: Int) {
            val ex = x + cos(ang) * len; val ey = y + sin(ang) * len
            paint.style = Paint.Style.STROKE
            paint.color = rgba(48, 56, 54, 0.85f); paint.strokeWidth = width
            val p = Path(); p.moveTo(x, y)
            p.quadTo(x + cos(ang + 0.22f) * len * 0.5f,
                y + sin(ang + 0.22f) * len * 0.5f, ex, ey)
            g.drawPath(p, paint)
            if (depth == 0) return
            val kids = if (depth > 2) 2 else if (rnd.next() < 0.65f) 2 else 1
            for (i in 0 until kids)
                branch(g, ex, ey,
                    ang + (if (i == 0) -1f else 1f) * (0.3f + rnd.next() * 0.45f),
                    len * (0.62f + rnd.next() * 0.2f),
                    max(0.7f, width * 0.66f), depth - 1)
        }
        prop(h * 0.3f, w * 0.08f - unit * 0.24f, h * 0.3f - unit * 0.42f,
            w * 0.08f + unit * 0.24f, h * 0.3f + 6f,
            listOf(Collider(w * 0.08f, h * 0.3f, unit * 0.028f + 3f))) { g ->
            branch(g, w * 0.08f, h * 0.3f, -PI.toFloat() / 2f + 0.14f,
                unit * 0.13f, unit * 0.016f, 4)
        }
        prop(h * 0.27f, w * 0.94f - unit * 0.24f, h * 0.27f - unit * 0.42f,
            w * 0.94f + unit * 0.24f, h * 0.27f + 6f,
            listOf(Collider(w * 0.94f, h * 0.27f, unit * 0.028f + 3f))) { g ->
            branch(g, w * 0.94f, h * 0.27f, -PI.toFloat() / 2f - 0.18f,
                unit * 0.11f, unit * 0.014f, 4)
        }

        // pagar rantai melintang tanah jauh, celah gerbang di jalan;
        // dinding dgn satu gerbang: dua collider segmen
        val fenceY = h * 0.315f; val fenceH = unit * 0.085f
        val gapL = cx - roadHalf(fenceY) - w * 0.02f
        val gapR = cx + roadHalf(fenceY) + w * 0.02f
        prop(fenceY, 0f, fenceY - fenceH - unit * 0.055f, w, fenceY + unit * 0.015f,
            listOf(Collider(0f, fenceY, 3f, gapL, fenceY, true),
                Collider(gapR, fenceY, 3f, w, fenceY, true))) { g ->
            for (seg in arrayOf(floatArrayOf(0f, gapL), floatArrayOf(gapR, w))) {
                g.save()
                g.clipRect(seg[0], fenceY - fenceH, seg[1], fenceY)
                paint.style = Paint.Style.STROKE; paint.strokeWidth = 0.8f
                paint.color = rgba(120, 132, 128, 0.4f)
                val step = max(7f, unit * 0.018f)
                var dx = seg[0] - fenceH
                while (dx < seg[1] + fenceH) {
                    g.drawLine(dx, fenceY, dx + fenceH, fenceY - fenceH, paint)
                    g.drawLine(dx, fenceY - fenceH, dx + fenceH, fenceY, paint)
                    dx += step
                }
                g.restore()
                paint.color = rgba(84, 96, 92, 0.75f)
                paint.strokeWidth = max(1.4f, unit * 0.005f)
                g.drawLine(seg[0], fenceY - fenceH, seg[1],
                    fenceY - fenceH + h * 0.004f, paint)
                val posts = max(2, ((seg[1] - seg[0]) / (w * 0.14f)).toInt())
                for (pi in 0..posts) {
                    val px = seg[0] + (seg[1] - seg[0]) * pi / posts
                    val tilt = if (px > w * 0.78f && px < w * 0.86f) 0.16f
                        else (rnd.next() - 0.5f) * 0.03f
                    g.save(); g.translate(px, fenceY); g.rotate(tilt * 57.2958f)
                    paint.style = Paint.Style.FILL; paint.color = hex("#5c6862")
                    g.drawRect(-unit * 0.004f, -fenceH * 1.06f,
                        unit * 0.004f, 0f, paint)
                    g.restore()
                    paint.color = rgba(214, 218, 210, 0.35f)
                    ellipse(g, px, fenceY + 2f, unit * 0.03f, unit * 0.008f)
                }
            }
            // gagak di rel pagar, satu-satunya penghuni
            val crx = w * 0.2f; val cry = fenceY - fenceH
            paint.style = Paint.Style.FILL; paint.color = hex("#2e3433")
            rotEllipse(g, crx, cry - unit * 0.016f, unit * 0.02f,
                unit * 0.014f, -20f)
            g.drawCircle(crx + unit * 0.016f, cry - unit * 0.03f,
                unit * 0.011f, paint)
            val beak = Path()
            beak.moveTo(crx + unit * 0.025f, cry - unit * 0.032f)
            beak.lineTo(crx + unit * 0.04f, cry - unit * 0.027f)
            beak.lineTo(crx + unit * 0.024f, cry - unit * 0.024f)
            beak.close(); g.drawPath(beak, paint)
            paint.style = Paint.Style.STROKE; paint.strokeWidth = unit * 0.006f
            g.drawLine(crx - unit * 0.016f, cry - unit * 0.01f,
                crx - unit * 0.038f, cry + unit * 0.004f, paint)
            paint.style = Paint.Style.FILL
        }

        // lampu jalan berulang dua sisi, nyala siang bolong; yg jauh
        // kebanyakan halo, pasangan terdekat jelas dr kabut
        fun lamp(g: Canvas, x: Float, y: Float, s: Float, side: Int) {
            shade(x, y + s * 0.02f, s * 0.16f, 0.22f)
            paint.style = Paint.Style.STROKE
            paint.color = hex("#454f4b")
            paint.strokeWidth = max(1.6f, s * 0.035f)
            val p = Path(); p.moveTo(x, y); p.lineTo(x, y - s)
            p.quadTo(x, y - s * 1.06f, x - side * s * 0.34f, y - s * 1.07f)
            g.drawPath(p, paint)
            val hx = x - side * s * 0.38f; val hy = y - s * 1.07f
            radGrad(hx, hy, s * 0.62f, intArrayOf(
                rgba(246, 196, 116, 0.62f), rgba(240, 190, 112, 0.22f),
                rgba(240, 190, 112, 0f)), floatArrayOf(0f, 0.35f, 1f))
            g.drawCircle(hx, hy, s * 0.62f, paint); paint.shader = null
            paint.color = hex("#39423e")
            val fixture = Path()
            fixture.moveTo(hx - s * 0.09f, hy - s * 0.015f)
            fixture.lineTo(hx + s * 0.09f, hy - s * 0.015f)
            fixture.lineTo(hx + s * 0.06f, hy + s * 0.035f)
            fixture.lineTo(hx - s * 0.06f, hy + s * 0.035f)
            fixture.close(); g.drawPath(fixture, paint)
            paint.color = hex("#ffe3ae")
            ellipse(g, hx, hy + s * 0.032f, s * 0.045f, s * 0.02f)
        }
        for (fy in floatArrayOf(0.09f, 0.2f, 0.36f, 0.58f)) {
            val yy = h * fy
            val s = unit * (0.1f + fy * 0.34f)
            for (side in intArrayOf(-1, 1)) {
                val lx = cx + side * (roadHalf(yy) + w * 0.04f)
                val hx = lx - side * s * 0.38f
                prop(yy, min(lx, hx) - s * 0.66f, yy - s * 1.74f,
                    max(lx, hx) + s * 0.66f, yy + 6f,
                    listOf(Collider(lx, yy, max(6f, s * 0.11f)))) { g ->
                    lamp(g, lx, yy, s, side)
                }
            }
        }

        // ayunan kosong lot kanan: dua dudukan, satu miring
        val swingX = w * 0.84f; val swingY = h * 0.6f
        val swingW = min(w * 0.23f, unit * 0.44f); val swingH = swingW * 0.52f
        prop(swingY, swingX - swingW * 0.62f, swingY - swingH - 6f,
            swingX + swingW * 0.62f, swingY + 6f,
            listOf(Collider(swingX, swingY, swingW * 0.5f))) { g ->
            shade(swingX, swingY + swingH * 0.06f, swingW * 0.55f, 0.2f)
            paint.style = Paint.Style.STROKE
            paint.color = hex("#4c5651")
            paint.strokeWidth = max(2f, swingW * 0.035f)
            for (end in floatArrayOf(-0.5f, 0.5f)) {
                val p = Path()
                p.moveTo(swingX + end * swingW - swingW * 0.09f, swingY)
                p.lineTo(swingX + end * swingW, swingY - swingH)
                p.lineTo(swingX + end * swingW + swingW * 0.09f, swingY)
                g.drawPath(p, paint)
            }
            g.drawLine(swingX - swingW * 0.54f, swingY - swingH,
                swingX + swingW * 0.54f, swingY - swingH, paint)
            for ((idx, off) in floatArrayOf(-0.24f, 0.24f).withIndex()) {
                val topX = swingX + off * swingW
                val seatY = swingY - swingH * if (idx == 0) 0.34f else 0.42f
                val sway = if (idx == 0) swingW * 0.015f else -swingW * 0.07f
                paint.color = rgba(70, 80, 76, 0.85f)
                paint.strokeWidth = max(1.2f, swingW * 0.016f)
                for (co in floatArrayOf(-0.07f, 0.07f))
                    g.drawLine(topX + co * swingW, swingY - swingH,
                        topX + co * swingW + sway, seatY, paint)
                g.save(); g.translate(topX + sway, seatY)
                g.rotate(if (idx == 0) 1.15f else -7.45f)
                paint.style = Paint.Style.FILL
                paint.color = hex(if (idx == 0) "#6d5a4c" else "#5d6a64")
                g.drawRect(-swingW * 0.1f, 0f, swingW * 0.1f,
                    max(2.5f, swingW * 0.035f), paint)
                g.restore()
                paint.style = Paint.Style.STROKE
            }
            paint.style = Paint.Style.FILL
            paint.color = rgba(146, 96, 66, 0.4f)
            for (end in floatArrayOf(-0.5f, 0.5f))
                ellipse(g, swingX + end * swingW, swingY - swingH * 0.94f,
                    swingW * 0.02f, swingH * 0.09f)
        }

        // satu kursi plastik putih, sendirian, ngadep jalan
        val chairX = w * 0.145f; val chairY = h * 0.545f
        val chairS = unit * 0.075f
        prop(chairY + chairS * 0.72f, chairX - chairS * 0.85f,
            chairY - chairS * 1.55f, chairX + chairS * 0.85f,
            chairY + chairS * 0.85f,
            listOf(Collider(chairX, chairY + chairS * 0.55f, chairS * 0.66f))) { g ->
            shade(chairX, chairY + chairS * 0.12f, chairS * 0.85f, 0.22f)
            g.save(); g.translate(chairX, chairY); g.rotate(-2.3f)
            paint.style = Paint.Style.FILL; paint.color = hex("#d8dcd4")
            val back = Path()
            back.moveTo(-chairS * 0.52f, -chairS * 0.28f)
            back.lineTo(-chairS * 0.46f, -chairS * 1.25f)
            back.quadTo(0f, -chairS * 1.42f, chairS * 0.46f, -chairS * 1.25f)
            back.lineTo(chairS * 0.52f, -chairS * 0.28f)
            back.close(); g.drawPath(back, paint)
            paint.color = rgba(96, 108, 102, 0.55f)
            for (off in floatArrayOf(-0.95f, -0.72f, -0.49f))
                g.drawRect(-chairS * 0.34f, chairS * off,
                    chairS * 0.34f, chairS * off + chairS * 0.09f, paint)
            paint.color = hex("#cfd4cb")
            val seat = Path()
            seat.moveTo(-chairS * 0.55f, -chairS * 0.28f)
            seat.lineTo(chairS * 0.55f, -chairS * 0.28f)
            seat.lineTo(chairS * 0.66f, chairS * 0.08f)
            seat.lineTo(-chairS * 0.66f, chairS * 0.08f)
            seat.close(); g.drawPath(seat, paint)
            paint.style = Paint.Style.STROKE
            paint.color = hex("#b9beb4")
            paint.strokeWidth = max(1.6f, chairS * 0.13f)
            for (off in floatArrayOf(-0.5f, 0.5f))
                g.drawLine(off * chairS, chairS * 0.02f,
                    off * chairS * 1.14f, chairS * 0.72f, paint)
            paint.style = Paint.Style.FILL
            g.restore()
        }

        // papan tanda kosong berkarat di kiri dekat, ga bilang apa-apa
        val signX = w * 0.135f; val signY = h * 0.9f; val signS = unit * 0.3f
        prop(signY, signX - signS * 0.48f, signY - signS * 1.28f,
            signX + signS * 0.48f, signY + 6f,
            listOf(Collider(signX, signY, max(7f, signS * 0.1f)))) { g ->
            shade(signX, signY + signS * 0.03f, signS * 0.3f, 0.24f)
            paint.style = Paint.Style.FILL; paint.color = hex("#525c57")
            g.drawRect(signX - signS * 0.022f, signY - signS,
                signX + signS * 0.022f, signY, paint)
            g.save(); g.translate(signX, signY - signS * 0.92f); g.rotate(-4f)
            val swd = signS * 0.78f; val sht = signS * 0.34f
            paint.color = hex("#9aa39a")
            g.drawRect(-swd / 2f, -sht / 2f, swd / 2f, sht / 2f, paint)
            paint.style = Paint.Style.STROKE
            paint.color = rgba(70, 80, 76, 0.6f)
            paint.strokeWidth = max(1.2f, signS * 0.012f)
            g.drawRect(-swd / 2f, -sht / 2f, swd / 2f, sht / 2f, paint)
            paint.style = Paint.Style.FILL
            repeat(7) {
                val rx = -swd * 0.4f + rnd.next() * swd * 0.8f
                paint.color = rgba(150, 98, 66, 0.25f + rnd.next() * 0.3f)
                g.drawRect(rx, -sht * 0.42f, rx + signS * 0.014f,
                    -sht * 0.42f + sht * (0.4f + rnd.next() * 0.55f), paint)
            }
            paint.color = rgba(84, 94, 90, 0.35f)
            g.drawRect(-swd * 0.36f, -sht * 0.16f, swd * 0.36f,
                -sht * 0.16f + sht * 0.1f, paint)
            g.drawRect(-swd * 0.28f, sht * 0.08f, swd * 0.28f,
                sht * 0.08f + sht * 0.1f, paint)
            g.restore()
        }

        // cone lalu lintas: satu jaga kekosongan, satu tumbang
        fun cone(g: Canvas, x: Float, y: Float, s: Float, fallen: Boolean) {
            shade(x, y + s * 0.08f, s * 0.55f, 0.2f)
            g.save(); g.translate(x, y)
            if (fallen) g.rotate(77.3f)
            paint.style = Paint.Style.FILL; paint.color = hex("#a86a4e")
            val body = Path()
            body.moveTo(-s * 0.34f, 0f); body.lineTo(-s * 0.09f, -s * 0.95f)
            body.lineTo(s * 0.09f, -s * 0.95f); body.lineTo(s * 0.34f, 0f)
            body.close(); g.drawPath(body, paint)
            paint.color = rgba(226, 228, 220, 0.75f)
            val band = Path()
            band.moveTo(-s * 0.2f, -s * 0.52f); band.lineTo(s * 0.2f, -s * 0.52f)
            band.lineTo(s * 0.26f, -s * 0.3f); band.lineTo(-s * 0.26f, -s * 0.3f)
            band.close(); g.drawPath(band, paint)
            paint.color = hex("#8f5a42")
            g.drawRect(-s * 0.46f, -s * 0.06f, s * 0.46f, s * 0.03f, paint)
            g.restore()
        }
        val coneX = cx + roadHalf(h * 0.82f) * 0.72f; val coneY = h * 0.82f
        val coneS = unit * 0.085f
        prop(coneY, coneX - coneS * 0.58f, coneY - coneS * 1.08f,
            coneX + coneS * 0.58f, coneY + coneS * 0.14f,
            listOf(Collider(coneX, coneY, coneS * 0.45f))) { g ->
            cone(g, coneX, coneY, coneS, false)
        }
        val downX = w * 0.2f; val downY = h * 0.74f; val downS = unit * 0.07f
        prop(downY + downS * 0.35f, downX - downS * 0.62f, downY - downS * 0.72f,
            downX + downS * 1.08f, downY + downS * 0.62f,
            listOf(Collider(downX + downS * 0.25f, downY + downS * 0.08f,
                downS * 0.58f))) { g ->
            cone(g, downX, downY, downS, true)
        }

        // rumput liar maksa lewat sambungan, kelabu-hijau jarang
        paint.style = Paint.Style.STROKE
        val tufts = (w * h / 9000f).toInt().coerceIn(0, 800)
        repeat(tufts) {
            val ty = rnd.next().pow(1.1f) * h; val tt = ty / h
            val tx = rnd.next() * w
            repeat(3 + rnd.pick(3)) {
                val blen = (4f + 13f * tt) * (0.5f + rnd.next() * 0.8f)
                val lean = (rnd.next() - 0.5f) * blen * 1.2f
                paint.color = rgba(104, 122, 104,
                    min(0.55f, (0.2f + 0.34f * tt) * (0.7f + rnd.next() * 0.6f)))
                paint.strokeWidth = (0.9f + 1.1f * tt) * (0.7f + rnd.next() * 0.6f)
                val bx = tx + (rnd.next() - 0.5f) * 5f
                val p = Path(); p.moveTo(bx, ty)
                p.quadTo(bx + lean * 0.2f, ty - blen * 0.6f,
                    bx + lean, ty - blen * (0.55f + rnd.next() * 0.45f))
                c.drawPath(p, paint)
            }
        }
        paint.style = Paint.Style.FILL

        // dinding kabut: separuh jauh dunia berhenti begitu aja
        val fogColors = intArrayOf(
            rgba(216, 222, 218, 0.9f), rgba(212, 219, 214, 0.78f),
            rgba(208, 216, 210, 0.52f), rgba(204, 212, 206, 0.24f),
            rgba(200, 208, 202, 0.08f), rgba(200, 208, 202, 0.02f))
        val fogStops = floatArrayOf(0f, 0.16f, 0.34f, 0.55f, 0.8f, 1f)
        linGrad(0f, h, fogColors, fogStops)
        c.drawRect(0f, 0f, w, h, paint); paint.shader = null
        // bank kabut rendah nggenang di antara lampu
        repeat(14) {
            val my = rnd.next().pow(1.5f) * h * 0.92f
            val mx = rnd.next() * w
            val mr = (80f + rnd.next() * 180f) * (0.5f + my / h)
            softPatch(c, mx, my, mr, mr * 0.13f, Color.rgb(224, 230, 225),
                0.2f - 0.12f * (my / h))
        }
        // satu lampu foreground kepotong tepi frame, terlalu dekat;
        // flicker-nya di lapisan depan FieldView (0.135w, 0.345h)
        prop(h * 1.02f, 0f, h * 0.335f - unit * 0.32f,
            w * 0.135f + unit * 0.32f, h * 1.02f,
            listOf(Collider(w * 0.035f, h * 0.99f, max(8f, unit * 0.024f))),
            fogWash = false) { g ->
            val lx = w * 0.035f
            paint.style = Paint.Style.STROKE
            paint.color = rgba(52, 60, 57, 0.92f)
            paint.strokeWidth = max(5f, unit * 0.02f)
            val p = Path()
            p.moveTo(lx, h * 1.02f); p.lineTo(lx, h * 0.36f)
            p.quadTo(lx, h * 0.335f, w * 0.125f, h * 0.34f)
            g.drawPath(p, paint)
            radGrad(w * 0.135f, h * 0.345f, unit * 0.3f, intArrayOf(
                rgba(248, 202, 124, 0.55f), rgba(242, 194, 116, 0.2f),
                rgba(242, 194, 116, 0f)), floatArrayOf(0f, 0.4f, 1f))
            g.drawCircle(w * 0.135f, h * 0.345f, unit * 0.3f, paint)
            paint.shader = null
            paint.style = Paint.Style.FILL; paint.color = hex("#333b38")
            val fixture = Path()
            fixture.moveTo(w * 0.1f, h * 0.338f)
            fixture.lineTo(w * 0.17f, h * 0.338f)
            fixture.lineTo(w * 0.158f, h * 0.356f)
            fixture.lineTo(w * 0.112f, h * 0.356f)
            fixture.close(); g.drawPath(fixture, paint)
            paint.color = hex("#ffe9bb")
            ellipse(g, w * 0.135f, h * 0.357f, w * 0.02f, h * 0.006f)
        }
        // vignette: tepi kota jatuh ke muram
        radGrad(w / 2f, h / 2f, max(w, h) * 0.8f, intArrayOf(
            rgba(34, 44, 42, 0f), rgba(34, 44, 42, 0f),
            rgba(34, 44, 42, 0.36f)),
            floatArrayOf(0f, min(w, h) * 0.5f / max(w, h), 1f))
        c.drawRect(0f, 0f, w, h, paint); paint.shader = null

        // sprite prop lepas dr dinding kabut + vignette di atas, jd
        // atmosfer yg sama dicuci balik ke pikselnya doang
        // (source-atop); lampu foreground cm kena vignette
        if (props != null) {
            val wash = Paint()
            wash.xfermode = android.graphics.PorterDuffXfermode(
                android.graphics.PorterDuff.Mode.SRC_ATOP)
            for (p in made) {
                val g = Canvas(p.bitmap)
                g.scale(density, density); g.translate(-p.x, -p.y)
                if (p.fogWash) {
                    wash.shader = LinearGradient(0f, 0f, 0f, h,
                        fogColors, fogStops, Shader.TileMode.CLAMP)
                    g.drawRect(p.x, p.y, p.x + p.w, p.y + p.h, wash)
                }
                wash.shader = RadialGradient(w / 2f, h / 2f, max(w, h) * 0.8f,
                    intArrayOf(rgba(34, 44, 42, 0f), rgba(34, 44, 42, 0f),
                        rgba(34, 44, 42, 0.36f)),
                    floatArrayOf(0f, min(w, h) * 0.5f / max(w, h), 1f),
                    Shader.TileMode.CLAMP)
                g.drawRect(p.x, p.y, p.x + p.w, p.y + p.h, wash)
                p.bitmap.prepareToDraw()
            }
        }
        paint.alpha = 255; paint.shader = null; paint.style = Paint.Style.FILL
    }

    private fun makeProp(props: MutableList<Prop>?, baseY: Float,
                         x0: Float, y0: Float, x1: Float, y1: Float,
                         colliders: List<Collider>, density: Float,
                         draw: (Canvas) -> Unit, direct: Canvas?,
                         fogWash: Boolean = true) {
        if (props == null) { direct?.let(draw); return }
        val pw = max(2, ((x1 - x0) * density).toInt())
        val ph = max(2, ((y1 - y0) * density).toInt())
        val bmp = Bitmap.createBitmap(pw, ph, Bitmap.Config.ARGB_8888)
        val pc = Canvas(bmp)
        pc.scale(density, density); pc.translate(-x0, -y0)
        paint.strokeCap = Paint.Cap.ROUND; paint.strokeJoin = Paint.Join.ROUND
        draw(pc)
        props.add(Prop(baseY, bmp, x0, y0, x1 - x0, y1 - y0, colliders, fogWash))
    }

    /** Genangan Kota Berkabut [xFrac, yFrac, rxUnitFrac] buat
     *  refleksi, geometri sama dgn yg dibakar painter di atas:
     *  (cx+roadHalf(0.74h)*0.42, 0.74h, 0.15unit),
     *  (0.15w, 0.66h, 0.1unit), (cx-roadHalf(0.46h)*0.4, 0.46h, 0.075unit). */
    val FOG_PUDDLES = listOf(
        floatArrayOf(0.61495f, 0.74f, 0.15f),
        floatArrayOf(0.15f, 0.66f, 0.1f),
        floatArrayOf(0.41908f, 0.46f, 0.075f))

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
            for (i in 0 until 4) {
                paint.color = fruit[i]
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
