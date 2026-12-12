package com.nanobuo.mypodder.data.db

import androidx.room.Database
import androidx.room.RoomDatabase
import androidx.room.migration.Migration
import androidx.sqlite.db.SupportSQLiteDatabase

@Database(
    entities = [Podcast::class, Episode::class, QueueEntry::class, Chapter::class, ListeningEntry::class, RemoteListening::class,
        AdSegment::class, AdAnalysis::class],
    version = 8,
    exportSchema = false,
)
abstract class AppDatabase : RoomDatabase() {
    companion object {
        /** v2: categorie del podcast, usate per i suggerimenti. */
        val MIGRATION_1_2 = object : Migration(1, 2) {
            override fun migrate(db: SupportSQLiteDatabase) {
                db.execSQL("ALTER TABLE podcasts ADD COLUMN categories TEXT")
            }
        }

        /** v3: istante dell'ultima modifica dello stato di ascolto, per la sincronizzazione. */
        val MIGRATION_2_3 = object : Migration(2, 3) {
            override fun migrate(db: SupportSQLiteDatabase) {
                db.execSQL("ALTER TABLE episodes ADD COLUMN stateUpdatedAt INTEGER NOT NULL DEFAULT 0")
                // Gli episodi già ascoltati partono come modificati: vanno caricati alla prima sincronizzazione.
                db.execSQL(
                    "UPDATE episodes SET stateUpdatedAt = MAX(lastPlayedAt, COALESCE(completedAt, 0)) " +
                        "WHERE positionMs > 0 OR completed = 1"
                )
            }
        }

        /** v4: statistiche sincronizzate (data di modifica e ascolti degli altri dispositivi). */
        val MIGRATION_3_4 = object : Migration(3, 4) {
            override fun migrate(db: SupportSQLiteDatabase) {
                // 1: le statistiche già presenti vengono caricate alla prima sincronizzazione.
                db.execSQL("ALTER TABLE listening ADD COLUMN updatedAt INTEGER NOT NULL DEFAULT 1")
                db.execSQL(
                    "CREATE TABLE IF NOT EXISTS remote_listening (deviceId TEXT NOT NULL, day INTEGER NOT NULL, " +
                        "feedUrl TEXT NOT NULL, guid TEXT NOT NULL, listenedMs INTEGER NOT NULL, contentMs INTEGER NOT NULL, " +
                        "completed INTEGER NOT NULL, PRIMARY KEY(deviceId, day, feedUrl, guid))"
                )
            }
        }

        /** v5: parte iniziale e finale da saltare per ogni podcast. */
        val MIGRATION_4_5 = object : Migration(4, 5) {
            override fun migrate(db: SupportSQLiteDatabase) {
                db.execSQL("ALTER TABLE podcasts ADD COLUMN skipIntroMs INTEGER NOT NULL DEFAULT 0")
                db.execSQL("ALTER TABLE podcasts ADD COLUMN skipOutroMs INTEGER NOT NULL DEFAULT 0")
                db.execSQL("ALTER TABLE podcasts ADD COLUMN settingsUpdatedAt INTEGER NOT NULL DEFAULT 0")
            }
        }

        /** v8: potenziamento della voce e nuovi episodi in coda, per podcast. */
        val MIGRATION_7_8 = object : Migration(7, 8) {
            override fun migrate(db: SupportSQLiteDatabase) {
                db.execSQL("ALTER TABLE podcasts ADD COLUMN voiceBoost INTEGER NOT NULL DEFAULT 0")
                db.execSQL("ALTER TABLE podcasts ADD COLUMN queueNew INTEGER NOT NULL DEFAULT -1")
            }
        }

        /** v7: podcast ascoltati senza iscriversi (dall'anteprima). */
        val MIGRATION_6_7 = object : Migration(6, 7) {
            override fun migrate(db: SupportSQLiteDatabase) {
                db.execSQL("ALTER TABLE podcasts ADD COLUMN subscribed INTEGER NOT NULL DEFAULT 1")
            }
        }

        /** v6: pubblicità riconosciute negli episodi scaricati. */
        val MIGRATION_5_6 = object : Migration(5, 6) {
            override fun migrate(db: SupportSQLiteDatabase) {
                db.execSQL(
                    "CREATE TABLE IF NOT EXISTS ad_segments (episodeId INTEGER NOT NULL, startMs INTEGER NOT NULL, " +
                        "endMs INTEGER NOT NULL, source TEXT NOT NULL, PRIMARY KEY(episodeId, startMs, source))"
                )
                db.execSQL(
                    "CREATE TABLE IF NOT EXISTS ad_analysis (episodeId INTEGER NOT NULL, podcastId INTEGER NOT NULL, " +
                        "analyzedAt INTEGER NOT NULL, fingerprint TEXT, insertedChecked INTEGER NOT NULL, PRIMARY KEY(episodeId))"
                )
            }
        }
    }

    abstract fun podcastDao(): PodcastDao
    abstract fun episodeDao(): EpisodeDao
    abstract fun queueDao(): QueueDao
    abstract fun chapterDao(): ChapterDao
    abstract fun listeningDao(): ListeningDao
    abstract fun adDao(): AdDao
}
