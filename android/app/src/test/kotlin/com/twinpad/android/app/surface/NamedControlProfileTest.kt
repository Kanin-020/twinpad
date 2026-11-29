package com.twinpad.android.app.surface

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.File

/**
 * TEST-0264 — verifies SPEC-008 §5/§6/§11 (CR-157): perfiles nombrados con
 * alcance global o de juego, precedencia juego → global → preset, movimiento y
 * redimensión acotados a la superficie, validación del documento persistido y
 * borrado único de JSON legacy por juego (TEST-0264) y eliminación con fallback
 * por precedencia (TEST-0266).
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [31])
class NamedControlProfileTest {
    private fun button(
        id: String,
        x: Float = 0.1f,
        y: Float = 0.1f,
        w: Float = 0.1f,
        h: Float = 0.1f,
    ): TouchControl = TouchControl(id, "button", id.uppercase(), "button_a", x, y, w, h)

    private fun profile(
        name: String,
        scope: ProfileScope,
        game: String = "",
    ): NamedControlProfile =
        NamedControlProfile(
            name = name,
            scope =
                if (scope == ProfileScope.GAME) {
                    NamedControlProfile.SCOPE_GAME
                } else {
                    NamedControlProfile.SCOPE_GLOBAL
                },
            game = game,
            controls = listOf(button("$name-button")),
        )

    @Test
    fun precedence_is_game_then_global_then_preset() {
        val gameProfile = profile("juego", ProfileScope.GAME, game = "cemu")
        val globalProfile = profile("global", ProfileScope.GLOBAL)
        val library =
            ProfileLibrary(
                profiles = listOf(globalProfile, gameProfile),
                activeGlobal = "global",
                selectedByGame = mapOf("cemu" to "juego"),
            )

        assertEquals("juego", library.resolve("cemu")?.name)
        assertEquals("global", library.resolve("dusklight")?.name)
        assertNull(ProfileLibrary(listOf(gameProfile)).resolve("cemu"))
    }

    @Test
    fun preset_selection_overrides_the_active_global() {
        val library =
            ProfileLibrary(listOf(profile("global", ProfileScope.GLOBAL)), activeGlobal = "global")
                .withGameSelection("cemu", ProfileLibrary.PRESET_SELECTION)

        assertNull(library.resolve("cemu"))
        assertEquals("global", library.resolve("dusklight")?.name)
    }

    @Test
    fun game_profile_of_another_game_is_not_applied() {
        val library = ProfileLibrary(listOf(profile("otro", ProfileScope.GAME, game = "dusklight")))
        assertNull(library.resolve("cemu"))
    }

    @Test
    fun moving_clamps_the_control_inside_the_surface() {
        val control = button("mover", x = 0.5f, y = 0.5f, w = 0.2f, h = 0.2f)
        val movedRight = control.movedTo(0.95f, 0.95f)
        assertEquals(0.8f, movedRight.x, EPSILON)
        assertEquals(0.8f, movedRight.y, EPSILON)
        assertEquals(0.2f, movedRight.w, EPSILON)

        val movedLeft = control.movedTo(-0.5f, -0.5f)
        assertEquals(0f, movedLeft.x, EPSILON)
        assertEquals(0f, movedLeft.y, EPSILON)
    }

    @Test
    fun resizing_keeps_the_origin_and_the_minimum_size() {
        val control = button("tamaño", x = 0.3f, y = 0.3f, w = 0.2f, h = 0.2f)
        val grown = control.resizedTo(0.5f, 0.4f)
        assertEquals(0.3f, grown.x, EPSILON)
        assertEquals(0.3f, grown.y, EPSILON)
        assertEquals(0.5f, grown.w, EPSILON)
        assertEquals(0.4f, grown.h, EPSILON)

        val tiny = control.resizedTo(0.001f, 0.001f)
        assertEquals(0.05f, tiny.w, EPSILON)
        assertEquals(0.05f, tiny.h, EPSILON)

        val overflowing = control.resizedTo(2f, 2f)
        assertEquals(0.7f, overflowing.w, EPSILON)
        assertEquals(0.7f, overflowing.h, EPSILON)
    }

    @Test
    fun drag_moves_and_resizes_only_the_copy() {
        val draft =
            ProfileDraft(
                name = "borrador",
                scope = ProfileScope.GAME,
                game = "cemu",
                controls = listOf(button("mover", x = 0.2f, y = 0.2f, w = 0.2f, h = 0.2f)),
            )
        val move = beginDrag(draft, 0.25f, 0.25f) ?: error("sin control bajo el punto")
        val moved = draft.applyDrag(move, 0.35f, 0.35f)
        assertEquals(0.3f, moved.controls.single().x, EPSILON)
        assertEquals(0.2f, draft.controls.single().x, EPSILON)

        // La esquina inferior derecha redimensiona en lugar de mover.
        val corner = beginDrag(draft, 0.39f, 0.39f) ?: error("sin control bajo la esquina")
        assertEquals(EditGesture.RESIZE, corner.gesture)
        val resized = draft.applyDrag(corner, 0.49f, 0.49f)
        assertEquals(0.3f, resized.controls.single().w, EPSILON)
        assertEquals(0.2f, resized.controls.single().x, EPSILON)
    }

    /** TEST-0266: limpia referencias y aplica el siguiente perfil de la precedencia. */
    @Test
    fun deleting_profile_clears_selections_and_resolves_the_next_precedence() {
        val global = profile("global", ProfileScope.GLOBAL)
        val game = profile("cemu", ProfileScope.GAME, game = "cemu")
        val library =
            ProfileLibrary(
                profiles = listOf(global, game),
                activeGlobal = "global",
                selectedByGame = mapOf("cemu" to "cemu"),
            )

        val withoutGame = library.withoutProfile("cemu")
        assertNull(withoutGame.selectedByGame["cemu"])
        assertEquals("global", withoutGame.resolve("cemu")?.name)

        val withoutGlobal = withoutGame.withoutProfile("global")
        assertNull(withoutGlobal.activeGlobal)
        assertNull(withoutGlobal.resolve("cemu"))
    }

    @Test
    fun codec_round_trips_profiles_and_selections() {
        val library =
            ProfileLibrary(
                profiles = listOf(profile("global", ProfileScope.GLOBAL), profile("cemu", ProfileScope.GAME, "cemu")),
                activeGlobal = "global",
                selectedByGame = mapOf("cemu" to "cemu"),
            )

        val decoded = NamedProfileCodec.decode(NamedProfileCodec.encode(library.toDocument()))
        assertEquals(library.profiles, decoded.profiles)
        assertEquals("global", decoded.activeGlobal)
        assertEquals("cemu", decoded.selectedByGame["cemu"])
    }

    @Test
    fun codec_rejects_duplicate_names_and_missing_games() {
        val duplicate =
            NamedProfileCodec.Document(
                format = NamedProfileCodec.FORMAT,
                profiles = listOf(profile("igual", ProfileScope.GLOBAL), profile("igual", ProfileScope.GLOBAL)),
            )
        assertThrows(ProfileException::class.java) { NamedProfileCodec.encode(duplicate) }

        val gameWithoutGame =
            NamedProfileCodec.Document(
                format = NamedProfileCodec.FORMAT,
                profiles = listOf(profile("sin-juego", ProfileScope.GAME)),
            )
        assertThrows(ProfileException::class.java) { NamedProfileCodec.encode(gameWithoutGame) }
    }

    @Test
    fun store_persists_profiles_and_selection(): Unit =
        runBlocking {
            val context = ApplicationProvider.getApplicationContext<Context>()
            val store = ControlProfileStore(context)
            val library =
                ProfileLibrary(listOf(profile("global", ProfileScope.GLOBAL)), activeGlobal = "global")
            assertTrue(store.save(library))
            assertEquals(library, store.library())
        }

    /** TEST-0266: persiste el borrado del perfil nombrado. */
    @Test
    fun store_delete_persists_the_library_without_the_profile(): Unit =
        runBlocking {
            val context = ApplicationProvider.getApplicationContext<Context>()
            val store = ControlProfileStore(context)
            val library =
                ProfileLibrary(
                    profiles = listOf(profile("drop", ProfileScope.GLOBAL)),
                    activeGlobal = "drop",
                )
            assertTrue(store.save(library))

            val updated = store.deleteProfile("drop")
            assertEquals(ProfileLibrary(), updated)
            assertEquals(ProfileLibrary(), store.library())
        }

    @Test
    fun legacy_game_profiles_are_deleted_once(): Unit =
        runBlocking {
            val context = ApplicationProvider.getApplicationContext<Context>()
            val legacy = File(context.filesDir, "profiles/cemu.json")
            legacy.parentFile?.mkdirs()
            legacy.writeText("{}")
            val store = ControlProfileStore(context)

            store.discardLegacyProfilesOnce()
            assertFalse(legacy.exists())

            // La marca de limpieza evita borrar perfiles nuevos creados después.
            legacy.parentFile?.mkdirs()
            legacy.writeText("{}")
            ControlProfileStore(context).discardLegacyProfilesOnce()
            assertTrue(legacy.exists())
            legacy.delete()
            Unit
        }

    private companion object {
        const val EPSILON = 1e-4f
    }
}
