package com.nanobuo.mypodder.playback

import android.media.audiofx.DynamicsProcessing
import android.media.audiofx.LoudnessEnhancer
import android.os.Build

/**
 * Potenziamento della voce per i podcast registrati male, con gli effetti audio di sistema
 * applicati alla sessione audio del player: toglie i bassi che rimbombano, alza le frequenze del
 * parlato, uniforma il volume (compressore) e alza il livello senza distorcere (limitatore).
 * Su Android 8 (senza DynamicsProcessing) alza solo il volume percepito.
 */
class VoiceBoost(private val sessionId: Int) {
    private var dynamics: DynamicsProcessing? = null
    private var loudness: LoudnessEnhancer? = null

    fun set(on: Boolean) {
        runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                val fx = dynamics ?: if (on) createDynamics().also { dynamics = it } else return
                fx.enabled = on
            } else {
                val fx = loudness ?: if (on) LoudnessEnhancer(sessionId).also {
                    it.setTargetGain(600)
                    loudness = it
                } else return
                fx.enabled = on
            }
        }
    }

    fun release() {
        runCatching { dynamics?.release() }
        runCatching { loudness?.release() }
        dynamics = null
        loudness = null
    }

    @androidx.annotation.RequiresApi(Build.VERSION_CODES.P)
    private fun createDynamics(): DynamicsProcessing {
        // Equalizzatore: ogni banda arriva fino alla sua frequenza di taglio (Hz) con il guadagno indicato (dB).
        val eqBands = listOf(120f to -8f, 400f to -2f, 1_000f to 0f, 4_000f to 5f, 8_000f to 2f, 20_000f to 0f)
        val config = DynamicsProcessing.Config.Builder(
            DynamicsProcessing.VARIANT_FAVOR_FREQUENCY_RESOLUTION,
            2,
            true, eqBands.size,
            true, 1,
            false, 0,
            true,
        ).build()
        val fx = DynamicsProcessing(0, sessionId, config)
        val eq = DynamicsProcessing.Eq(true, true, eqBands.size)
        eqBands.forEachIndexed { i, (cutoff, gain) -> eq.setBand(i, DynamicsProcessing.EqBand(true, cutoff, gain)) }
        fx.setPreEqAllChannelsTo(eq)
        // Compressore su tutta la banda: le parti piano si sentono, quelle forti non saltano.
        val mbc = DynamicsProcessing.Mbc(true, true, 1)
        mbc.setBand(0, DynamicsProcessing.MbcBand(true, 20_000f, 5f, 150f, 4f, -30f, 8f, -90f, 1f, 0f, 9f))
        fx.setMbcAllChannelsTo(mbc)
        fx.setLimiterAllChannelsTo(DynamicsProcessing.Limiter(true, true, 0, 1f, 60f, 10f, -1f, 0f))
        return fx
    }
}
