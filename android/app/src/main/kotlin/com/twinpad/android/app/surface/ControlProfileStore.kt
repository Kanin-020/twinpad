package com.twinpad.android.app.surface

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File

/**
 * Persistencia de perfiles táctiles (SPEC-008 §5, CR-157): un documento con
 * los perfiles nombrados globales y por juego, el global activo y la
 * selección por juego. La corrupción se descarta y cae al preset (§9).
 * Toda E/S fuera del hilo principal (ENG §9).
 *
 * Los perfiles JSON por juego de versiones anteriores se eliminan una sola
 * vez (decisión del owner: no se migran); la marca de limpieza evita repetir
 * el borrado en cada arranque.
 */
class ControlProfileStore(
    context: Context,
) {
    private val appContext = context.applicationContext
    private val preferences = appContext.getSharedPreferences(PREFERENCES_NAME, Context.MODE_PRIVATE)
    private val legacyDir: File get() = File(appContext.filesDir, LEGACY_DIR)

    /** Borra los perfiles legacy una sola vez (SPEC-008 §11 R7). */
    suspend fun discardLegacyProfilesOnce() =
        withContext(Dispatchers.IO) {
            if (preferences.getBoolean(KEY_LEGACY_CLEARED, false)) return@withContext
            legacyDir.deleteRecursively()
            preferences.edit().putBoolean(KEY_LEGACY_CLEARED, true).commit()
        }

    /** Biblioteca vigente; documento ausente o corrupto → biblioteca vacía. */
    suspend fun library(): ProfileLibrary =
        withContext(Dispatchers.IO) {
            val text = preferences.getString(KEY_DOCUMENT, null) ?: return@withContext ProfileLibrary()
            runCatching { NamedProfileCodec.decode(text) }
                .map(ProfileLibrary::from)
                .getOrElse { ProfileLibrary() }
        }

    /** Guarda la biblioteca validada; `false` si la validación la rechaza. */
    suspend fun save(library: ProfileLibrary): Boolean =
        withContext(Dispatchers.IO) {
            val text =
                try {
                    NamedProfileCodec.encode(library.toDocument())
                } catch (e: ProfileException) {
                    return@withContext false
                }
            preferences.edit().putString(KEY_DOCUMENT, text).apply()
            true
        }

    /** Crea o reemplaza [profile] y devuelve la biblioteca resultante. */
    suspend fun saveProfile(profile: NamedControlProfile): ProfileLibrary? {
        val current = library()
        val updated = current.withProfile(profile)
        return if (save(updated)) updated else null
    }

    /** Elimina un perfil por nombre y limpia sus selecciones. */
    suspend fun deleteProfile(name: String): ProfileLibrary? {
        val updated = library().withoutProfile(name)
        return if (save(updated)) updated else null
    }

    private companion object {
        const val PREFERENCES_NAME = "twinpad_touch_profiles"
        const val KEY_DOCUMENT = "profiles_v2"
        const val KEY_LEGACY_CLEARED = "legacy_profiles_cleared"
        const val LEGACY_DIR = "profiles"
    }
}
