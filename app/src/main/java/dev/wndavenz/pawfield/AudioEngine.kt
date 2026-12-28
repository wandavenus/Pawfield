package dev.wndavenz.pawfield

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.media.MediaPlayer
import android.media.SoundPool
import android.os.Handler
import android.os.Looper
import kotlin.math.abs
import kotlin.random.Random

/**
 * Engine audio Pawfield: bawaan Android aja, tanpa library
 * luar. Loop panjang (musik siang, jangkrik, burung, hujan,
 * angin) pake MediaPlayer per kategori dngn volume di-fade
 * ngikutin waktu/cuaca ladang; sfx pendek (hewan, UI, emote)
 * pake SoundPool biar latensi ketuk rendah + bs numpuk.
 * ExoPlayer/FMOD/Wwise/Oboe ga perlu: ga ada streaming,
 * ga ada DSP real-time, cm loop + one-shot dr aset lokal.
 *
 * Format: loop Opus dlm .ogg 48 kHz (musik 64 kbps,
 * ambience 40 kbps VBR; decoder Opus Android 10+/API 29,
 * Mi 9T API 30 aman), sfx Vorbis .ogg 44,1 kHz q3 (SoundPool
 * paling aman di Vorbis, file-nya kecil-kecil). Semua aset
 * dinormalisasi loudness sblm masuk: musik -21 LUFS,
 * ambience -27 LUFS, sfx -17..-19 LUFS, true peak <= -1,5.
 */
class AudioEngine(private val context: Context) {
    var musicVolume: Int = VolumeSetting.DEFAULT_MUSIC
    var sfxVolume: Int = VolumeSetting.DEFAULT_SFX

    private val handler = Handler(Looper.getMainLooper())
    /**
     * Jalanin operasi audio yg boleh gagal diam-diam: error
     * MediaPlayer/SoundPool/focus (IllegalState pas player udh
     * release, dsb) ga boleh crash app, cukup operasinya
     * dilewatin. Pengganti runCatching statement yg return
     * value-nya ga kepake (warning compiler 1.14).
     */
    private inline fun swallow(block: () -> Unit) {
        try {
            block()
        } catch (_: Exception) {
            // Sengaja ditelen, lihat komentar di atas.
        }
    }

    private val rnd = Random.Default
    private var running = false
    private var duckFactor = 1f
    private var focusPaused = false

    /**
     * Satu kategori loop: dua player dirantai setNextMediaPlayer
     * biar sambungan ujung-awal gapless. isLooping MediaPlayer
     * restart-nya seek ke awal dan bs ninggalin gap decode yg
     * kerasa patah di musik; player berikutnya yg udh prepared
     * mulai persis pas yg skrng selesai, trus yg selesai
     * disiapin lg jd berikutnya.
     */
    private inner class Loop(
        val variants: Array<String>,
        val categoryGain: Float
    ) {
        var player: MediaPlayer? = null
        var nextPlayer: MediaPlayer? = null
        var variant = -1
        var weight = 0f
        var target = 0f
        private var retryAtMs = 0L

        private fun newPlayer(forVariant: Int): MediaPlayer? {
            val mp = MediaPlayer()
            return try {
                mp.setAudioAttributes(musicAttrs)
                context.assets.openFd("audio/${variants[forVariant]}.ogg")
                    .use { mp.setDataSource(it.fileDescriptor, it.startOffset, it.length) }
                mp.setVolume(0f, 0f)
                mp.setOnCompletionListener { onCompleted(it) }
                mp.setOnErrorListener { p, _, _ -> onPlayerError(p); true }
                mp.prepare()
                mp
            } catch (_: Exception) {
                // Player yg gagal prepare wajib di-release, bkn
                // dibuang referensinya (leak, audit 1.16).
                swallow { mp.release() }
                null
            }
        }

        private fun onPlayerError(p: MediaPlayer) {
            // Error decoder di tengah main: buang player-nya,
            // fadeTick bikin lg sesudah backoff. Tanpa ini loop
            // mati permanen di Error state.
            if (p === player) player = null
            if (p === nextPlayer) nextPlayer = null
            swallow { p.release() }
            retryAtMs = android.os.SystemClock.uptimeMillis() + 5000
        }

        fun ensurePlayer() {
            if (android.os.SystemClock.uptimeMillis() < retryAtMs) return
            if (player == null) {
                variant = rnd.nextInt(variants.size)
                player = newPlayer(variant)
                if (player == null) {
                    // Gagal permanen (mis. codec ga ada) ga boleh
                    // retry+bocor 4x/detik dr fadeTick.
                    retryAtMs = android.os.SystemClock.uptimeMillis() + 30000
                    return
                }
            }
            if (nextPlayer == null) {
                nextPlayer = newPlayer(variant)
                nextPlayer?.let { n ->
                    swallow { player?.setNextMediaPlayer(n) }
                }
            }
        }

        private fun onCompleted(done: MediaPlayer) {
            // Player berikutnya udh mulai jalan dr setNextMediaPlayer;
            // tukar peran, siapin yg selesai jd berikutnya lg.
            if (done !== player) return
            if (nextPlayer == null) {
                // Player cadangan gagal dibuat: restart yg ini aja.
                applyVolume()
                return
            }
            player = nextPlayer
            nextPlayer = null
            // Varian rotasi tiap sambungan biar ga monoton
            // antar loop, bkn cm antar sesi.
            if (variants.size > 1) {
                var v = rnd.nextInt(variants.size)
                if (v == variant) v = (v + 1) % variants.size
                variant = v
            }
            val prepared = runCatching {
                done.reset()
                done.setAudioAttributes(musicAttrs)
                context.assets.openFd("audio/${variants[variant]}.ogg")
                    .use { done.setDataSource(it.fileDescriptor, it.startOffset, it.length) }
                done.setOnCompletionListener { onCompleted(it) }
                done.setOnErrorListener { p, _, _ -> onPlayerError(p); true }
                done.prepare()
                player?.setNextMediaPlayer(done)
                true
            }.getOrDefault(false)
            if (prepared) {
                nextPlayer = done
            } else {
                // Jangan assign player yg di-release jd nextPlayer.
                swallow { done.release() }
            }
            applyVolume()
        }

        fun applyVolume() {
            val p = player ?: return
            val v = (VolumeSetting.gain(musicVolume) * categoryGain *
                weight * duckFactor).coerceIn(0f, 1f)
            swallow { p.setVolume(v, v) }
            swallow { nextPlayer?.setVolume(v, v) }
            val shouldPlay = running && !focusPaused &&
                musicVolume > 0 && weight > 0.004f
            swallow {
                if (shouldPlay && !p.isPlaying) p.start()
                else if (!shouldPlay && p.isPlaying) p.pause()
            }
        }

        fun release() {
            swallow { player?.setOnCompletionListener(null) }
            swallow { nextPlayer?.setOnCompletionListener(null) }
            swallow { player?.release() }
            swallow { nextPlayer?.release() }
            player = null
            nextPlayer = null
            weight = 0f
        }
    }

    private val musicAttrs = AudioAttributes.Builder()
        .setUsage(AudioAttributes.USAGE_GAME)
        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
        .build()
    private val sfxAttrs = AudioAttributes.Builder()
        .setUsage(AudioAttributes.USAGE_GAME)
        .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
        .build()

    private val musicLoop = Loop(arrayOf(AudioAssets.MUSIC_DAY), 1f)
    private val cricketsLoop = Loop(AudioAssets.CRICKETS, 0.9f)
    private val birdsLoop = Loop(AudioAssets.BIRDS, 0.8f)
    private val rainLoop = Loop(AudioAssets.RAIN, 1.05f)
    private val windLoop = Loop(AudioAssets.WIND, 0.85f)
    private val loops = listOf(
        musicLoop, cricketsLoop, birdsLoop, rainLoop, windLoop
    )

    private var soundPool: SoundPool? = null
    private val sfxIds = mutableMapOf<String, Int>()
    private val sfxLoaded = mutableSetOf<Int>()

    private val audioManager =
        context.getSystemService(Context.AUDIO_SERVICE) as AudioManager
    private var focusRequest: AudioFocusRequest? = null
    private val focusListener = AudioManager.OnAudioFocusChangeListener { change ->
        when (change) {
            AudioManager.AUDIOFOCUS_LOSS -> {
                // Permanen: lepas request biar start berikutnya
                // minta ulang bersih, bkn nunggu GAIN yg ga dtg.
                focusPaused = true
                loops.forEach { it.applyVolume() }
                abandonFocus()
            }
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> {
                focusPaused = true
                loops.forEach { it.applyVolume() }
            }
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK -> {
                duckFactor = 0.25f
                loops.forEach { it.applyVolume() }
            }
            AudioManager.AUDIOFOCUS_GAIN -> {
                focusPaused = false
                duckFactor = 1f
                loops.forEach { it.applyVolume() }
            }
        }
    }

    /** Bobot lingkungan dr ladang, dipanggil berkala dr activity. */
    fun setEnvironment(weights: AudioAssets.LoopWeights) {
        musicLoop.target = weights.music
        cricketsLoop.target = weights.crickets
        birdsLoop.target = weights.birds
        rainLoop.target = weights.rain
        windLoop.target = weights.wind
    }

    private val fadeTick = object : Runnable {
        override fun run() {
            if (!running) return
            for (loop in loops) {
                // Crossfade halus +-4 dtk dr bobot skrng ke target.
                val delta = loop.target - loop.weight
                if (abs(delta) > 0.001f) {
                    loop.weight += delta.coerceIn(-0.06f, 0.06f)
                } else {
                    loop.weight = loop.target
                }
                if (loop.target > 0.01f) loop.ensurePlayer()
                // Kategori bobot nol lama (musik pas malam):
                // release decoder-nya, bikin lg pas target naik.
                if (loop.target <= 0.01f && loop.weight <= 0.004f &&
                    loop.player != null
                ) {
                    loop.release()
                }
                loop.applyVolume()
            }
            handler.postDelayed(this, 250)
        }
    }

    fun start() {
        if (running) return
        running = true
        // State fokus sesi lalu ga boleh nyangkut: grant awal
        // ga memanggil listener, jd reset di sini.
        duckFactor = 1f
        focusPaused = false
        requestFocus()
        ensureSoundPool()
        handler.removeCallbacks(fadeTick)
        handler.post(fadeTick)
    }

    fun stop() {
        running = false
        handler.removeCallbacks(fadeTick)
        loops.forEach { it.applyVolume() }
        abandonFocus()
        duckFactor = 1f
        focusPaused = false
    }

    fun release() {
        stop()
        loops.forEach { it.release() }
        swallow { soundPool?.release() }
        soundPool = null
        sfxIds.clear()
        sfxLoaded.clear()
    }

    private fun requestFocus() {
        val req = AudioFocusRequest.Builder(
            AudioManager.AUDIOFOCUS_GAIN
        )
            .setAudioAttributes(musicAttrs)
            .setOnAudioFocusChangeListener(focusListener, handler)
            .setWillPauseWhenDucked(false)
            .build()
        focusRequest = req
        val result = runCatching { audioManager.requestAudioFocus(req) }
            .getOrDefault(AudioManager.AUDIOFOCUS_REQUEST_FAILED)
        if (result != AudioManager.AUDIOFOCUS_REQUEST_GRANTED) {
            // FAILED/DELAYED (mis. lg telepon): diam dl sampe
            // listener GAIN, jangan main nimpa.
            focusPaused = true
        }
    }

    private fun abandonFocus() {
        focusRequest?.let {
            swallow { audioManager.abandonAudioFocusRequest(it) }
        }
        focusRequest = null
    }

    private fun ensureSoundPool() {
        if (soundPool != null) return
        val pool = SoundPool.Builder()
            .setMaxStreams(8)
            .setAudioAttributes(sfxAttrs)
            .build()
        soundPool = pool
        pool.setOnLoadCompleteListener { _, sampleId, status ->
            if (status == 0) {
                sfxLoaded.add(sampleId)
            } else {
                // Load gagal: buang id-nya biar ensure berikutnya
                // nyoba lg, bkn bisu permanen.
                sfxIds.entries.removeAll { it.value == sampleId }
            }
        }
        for (name in AudioAssets.ALL_SFX) {
            if (sfxIds.containsKey(name)) continue
            swallow {
                context.assets.openFd("audio/$name.ogg").use { fd ->
                    val id = pool.load(fd, 1)
                    if (id != 0) sfxIds[name] = id
                }
            }
        }
    }

    /** One-shot sfx; slider 0 / fokus ilang = ga bunyi. */
    fun playSfx(name: String, gainScale: Float = 1f) {
        if (!running || focusPaused || sfxVolume <= 0) return
        ensureSoundPool()
        val id = sfxIds[name] ?: return
        if (id !in sfxLoaded) return // load async blm kelar
        val v = (VolumeSetting.gain(sfxVolume) * gainScale * duckFactor)
            .coerceIn(0f, 1f)
        if (v <= 0f) return
        swallow { soundPool?.play(id, v, v, 1, 0, 1f) }
    }

    /** Sfx hewan pas diketuk: variasi acak + tap lembut di bawahnya. */
    fun playPet(petId: String) {
        val variants = AudioAssets.PET_SFX[petId] ?: return
        playSfx(AudioAssets.UI_TAP_PET, 0.5f)
        playSfx(variants[rnd.nextInt(variants.size)])
    }

    /** Slider berubah: loop langsung ngikutin, sfx berikutnya ngikutin. */
    fun onVolumesChanged() {
        loops.forEach { it.applyVolume() }
    }
}
