package com.nanobuo.mypodder.playback

import androidx.media3.common.Player

/**
 * Si sposta nell'episodio corrente anche se non è ancora stato preparato (app appena riaperta e
 * riproduzione ferma). In quello stato Media3 non sa se l'audio permette i salti e ignora seekTo
 * senza dare errori: si ricarica allora lo stesso episodio con la nuova posizione di partenza.
 */
fun Player.seekOrReload(positionMs: Long) {
    if (isCommandAvailable(Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM)) {
        seekTo(positionMs)
        return
    }
    val item = currentMediaItem ?: return
    // Almeno 1 ms: zero verrebbe preso dal servizio come "riprendi da dove eri".
    setMediaItems(listOf(item), 0, positionMs.coerceAtLeast(1))
}
