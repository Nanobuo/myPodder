package com.nanobuo.mypodder.playback

import android.app.Application
import androidx.media3.common.MediaItem
import androidx.media3.common.Player
import androidx.media3.exoplayer.ExoPlayer
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], application = Application::class)
class SeekingTest {
    /** App appena riaperta: episodio caricato a 60 s, non preparato e fermo. */
    @Test
    fun seeksBeforeTheEpisodeIsPrepared() {
        val player = ExoPlayer.Builder(RuntimeEnvironment.getApplication()).build()
        try {
            val item = MediaItem.Builder().setMediaId("7").setUri("https://example.com/a.mp3").build()
            player.setMediaItem(item, 60_000)
            assertEquals(Player.STATE_IDLE, player.playbackState)
            // È il motivo per cui seekTo da solo non basta: il comando non è disponibile.
            assertFalse(player.isCommandAvailable(Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM))

            player.seekOrReload(300_000)
            assertEquals(300_000, player.currentPosition)
            assertEquals("7", player.currentMediaItem?.mediaId)
            assertFalse(player.playWhenReady)

            player.seekOrReload(0)
            assertEquals(1, player.currentPosition)
        } finally {
            player.release()
        }
    }
}
