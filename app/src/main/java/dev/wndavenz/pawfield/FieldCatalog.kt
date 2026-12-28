package dev.wndavenz.pawfield

import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min

/**
 * Katalog Field Tambahan + efek grafis + kunci cuaca/waktu +
 * geometri fisik murni. Port perilaku Space Ladang Hewan
 * (disetujui pemilik 2026-12-28). Field berikutnya = satu
 * entri di [FIELDS] + layer-nya di FieldPaint.
 */
object FieldCatalog {
    data class FieldDef(val id: String, val name: String, val desc: String)

    val FIELDS = listOf(
        FieldDef("rumput", "Rumput Halus Pastel",
            "Serat rumput lembut sewarna, ladang tenang dan bersih."),
        FieldDef("bunga", "Padang Bunga Pastel",
            "Hamparan bunga pink, kuning, ungu, dan putih di atas rumput pastel."),
        FieldDef("pantai", "Pantai Pasir Pastel",
            "Pasir krem lembut, buih ombak, kerang, dan bintang laut di tepi laut pastel."),
        FieldDef("tandus", "Kota Berkabut",
            "Jalan kosong ditelan kabut pekat, lampu menyala di siang bolong, abu jatuh pelan, ayunan kosong dan kursi plastik sendirian."),
        FieldDef("salju", "Ladang Salju",
            "Hamparan salju putih bersih nyaris kosong, cuma gundukan salju lembut dan kilau halus."),
        FieldDef("danau", "Danau Cermin",
            "Air setenang cermin memantulkan langit, awan, dan pegunungan jauh; hewan-hewan jalan di atas refleksinya sendiri.")
    )
    const val DEFAULT_FIELD = "rumput"

    fun validateField(id: String?): String =
        if (FIELDS.any { it.id == id }) id!! else DEFAULT_FIELD

    /** Cuaca ceria mati di Kota Berkabut; hewan jalan lbh pelan. */
    fun cheerfulWeatherAllowed(fieldId: String) = fieldId != "tandus"
    fun fieldSpeedK(fieldId: String) = when (fieldId) {
        "tandus" -> 0.72f
        "danau" -> 0.94f
        else -> 1f
    }

    /** Refleksi Danau Cermin bawaan field, tanpa toggle. */
    fun builtinReflection(fieldId: String) = fieldId == "danau"

    /** Jejak kaki cm di Ladang Salju. */
    fun footprintsAllowed(fieldId: String) = fieldId == "salju"
}

/** Enam efek grafis, semua default mati (perintah pemilik). */
data class FxSettings(
    val cloudShadow: Boolean = false,
    val rim: Boolean = false,
    val grade: Boolean = false,
    val squash: Boolean = false,
    val footprints: Boolean = false,
    val reflection: Boolean = false
) {
    val onCount get() = listOf(
        cloudShadow, rim, grade, squash, footprints, reflection
    ).count { it }

    fun with(id: String, on: Boolean): FxSettings = when (id) {
        "cloudShadow" -> copy(cloudShadow = on)
        "rim" -> copy(rim = on)
        "grade" -> copy(grade = on)
        "squash" -> copy(squash = on)
        "footprints" -> copy(footprints = on)
        "reflection" -> copy(reflection = on)
        else -> this
    }

    fun get(id: String): Boolean = when (id) {
        "cloudShadow" -> cloudShadow
        "rim" -> rim
        "grade" -> grade
        "squash" -> squash
        "footprints" -> footprints
        "reflection" -> reflection
        else -> false
    }

    companion object {
        val DEFS = listOf(
            Triple("cloudShadow", "Bayangan Awan",
                "Bayangan awan besar jalan pelan di atas tanah, makin pekat pas mendung."),
            Triple("rim", "Rim Light",
                "Garis cahaya tipis di sisi sprite ngikutin arah matahari, bulan, atau lampu jalan."),
            Triple("grade", "Vignette + Color Grade",
                "Tepi layar digelapin lembut, gradasi warna ngikutin jam: pagi keemasan, malam biru."),
            Triple("squash", "Squash & Stretch",
                "Sprite memantul halus ngikutin langkah, trick, dan napas pas diam."),
            Triple("footprints", "Jejak Kaki",
                "Cap kaki bulet-bulet tertinggal di salju pas jalan lalu pudar pelan. Cuma muncul di Ladang Salju."),
            Triple("reflection", "Pantulan Genangan",
                "Bayangan hewan mantul di genangan Kota Berkabut, seluruh laut pantai sampe tengah (agak burik), dan genangan hujan. Di Danau Cermin refleksi hewan selalu aktif, tanpa toggle ini.")
        )
        fun all(on: Boolean) = FxSettings(on, on, on, on, on, on)
    }
}

/** Pilihan cuaca: null = Acak (siklus bebas), selain itu dikunci. */
object WeatherLock {
    val OPTIONS = listOf(
        null to "Acak", "clear" to "Cerah", "cloudy" to "Berawan",
        "drizzle" to "Gerimis", "rain" to "Hujan",
        "windy" to "Berangin", "foggy" to "Berkabut"
    )
    fun validate(id: String?): String? =
        if (OPTIONS.any { it.first == id }) id else null
    fun label(id: String?): String =
        OPTIONS.firstOrNull { it.first == id }?.second ?: "Acak"
}

/** Kunci waktu: null = jalan otomatis, selain itu jam 0..24 dikunci. */
object TimeLock {
    val PRESETS = listOf(
        "Pagi" to 7.5f, "Siang" to 12f, "Sore" to 16f,
        "Senja" to 18.3f, "Malam" to 21f, "Tengah Malam" to 0f
    )
    fun validateHour(hour: Float): Float =
        if (!hour.isFinite()) 12f else ((hour % 24f) + 24f) % 24f

    fun phaseLabel(hour: Float): String = when (validateHour(hour)) {
        in 4.5f..<8f -> "pagi"
        in 8f..<15.5f -> "siang"
        in 15.5f..<17.8f -> "sore"
        in 17.8f..<19.8f -> "senja keemasan"
        in 19.8f..<23f -> "malam"
        else -> "tengah malam"
    }

    fun clockLabel(hour: Float): String {
        // Bulatin ke menit total dl: 7,999 -> 08.00, bkn 07.59.
        val total = kotlin.math.round(validateHour(hour) * 60f).toInt() % (24 * 60)
        return "%02d.%02d".format(total / 60, total % 60)
    }
}

/**
 * Fisik murni: badan hewan lingkaran di bidang tanah (y diskala
 * 0,45 kek koordinat dunia ladang), collider objek lingkaran /
 * segmen (pagar + gerbang). Resolve = dorong keluar sepanjang
 * normal, bobot ngikutin massa: tidur ga bs digeser, duduk
 * hampir ga, jalan saling dorong.
 */
object Physics {
    data class Body(
        var x: Float, var y: Float, val radius: Float, val mass: Float
    )

    /** Massa per keadaan: tidur tak tergeser, duduk berat. */
    fun massFor(state: String, tricking: Boolean): Float = when {
        tricking -> 4f
        state == "sleep" -> Float.POSITIVE_INFINITY
        state == "sit" -> 6f
        state == "walk" -> 1f
        else -> 2.5f
    }

    /**
     * Pisahin dua badan yg tumpang tindih. Kembaliin overlap
     * sblm resolve (0 = ga nabrak). Y dunia = y layar / 0,45.
     */
    fun resolvePair(a: Body, b: Body): Float {
        val dx = b.x - a.x
        val dy = (b.y - a.y) / 0.45f
        val dist = hypot(dx, dy)
        val minDist = a.radius + b.radius
        if (dist >= minDist) return 0f
        val overlap = minDist - dist
        // Pusat persis sama: arah pisah deterministik, ga NaN.
        val nx = if (dist > 0.001f) dx / dist else 1f
        val ny = if (dist > 0.001f) dy / dist else 0f
        val invA = if (a.mass.isInfinite()) 0f else 1f / a.mass
        val invB = if (b.mass.isInfinite()) 0f else 1f / b.mass
        val invSum = invA + invB
        if (invSum <= 0f) return overlap
        val pushA = overlap * (invA / invSum)
        val pushB = overlap * (invB / invSum)
        a.x -= nx * pushA; a.y -= ny * pushA * 0.45f
        b.x += nx * pushB; b.y += ny * pushB * 0.45f
        return overlap
    }

    /** Dorong badan keluar collider lingkaran objek (tak tergeser). */
    fun resolveCircle(body: Body, cx: Float, cy: Float, radius: Float): Float {
        val dx = body.x - cx
        val dy = (body.y - cy) / 0.45f
        val dist = hypot(dx, dy)
        val minDist = body.radius + radius
        if (dist >= minDist) return 0f
        val overlap = minDist - dist
        val nx = if (dist > 0.001f) dx / dist else 0f
        val ny = if (dist > 0.001f) dy / dist else 1f
        body.x += nx * overlap
        body.y += ny * overlap * 0.45f
        return overlap
    }

    /** Dorong badan keluar collider segmen (pagar), gerbang = celah antar segmen. */
    fun resolveSegment(
        body: Body, x1: Float, y1: Float, x2: Float, y2: Float, radius: Float
    ): Float {
        val px = body.x; val py = body.y / 0.45f
        val ax = x1; val ay = y1 / 0.45f
        val bx = x2; val by = y2 / 0.45f
        val abx = bx - ax; val aby = by - ay
        val len2 = abx * abx + aby * aby
        val t = if (len2 <= 0f) 0f else
            (((px - ax) * abx + (py - ay) * aby) / len2).coerceIn(0f, 1f)
        val cx = ax + abx * t; val cy = ay + aby * t
        return resolveCircle(body, cx, cy * 0.45f, radius)
    }

    /** Kekuatan refleksi pantai: 0 di garis buih, penuh di laut dalam. */
    fun beachReflectionStrength(y: Float, shoreY: Float, h: Float): Float {
        if (h <= 0f) return 0f
        val depth = (shoreY - y) / (h * 0.075f)
        val t = depth.coerceIn(0f, 1f)
        return t * t * (3f - 2f * t)
    }

    /** Glitch picnic kurva Space: masuk 0,95 dtk, keluar
     *  0,9 dtk, kuadrat (max(gIn^2, gOut^2)) jd sputter
     *  melemah halus, bkn linear yg motong mendadak. */
    fun glitchAmount(t: Float, dur: Float): Float {
        if (dur <= 0f) return 0f
        val gIn = max(0f, 1f - t / 0.95f)
        val gOut = max(0f, 1f - (dur - t) / 0.9f)
        return max(gIn * gIn, gOut * gOut).coerceIn(0f, 1f)
    }

    fun clamp(v: Float, lo: Float, hi: Float) = max(lo, min(hi, v))
}
