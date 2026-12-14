package com.twinpad.android.app.ui

import android.content.Context
import android.widget.RadioGroup
import androidx.appcompat.app.AppCompatActivity
import androidx.test.core.app.ApplicationProvider
import com.twinpad.android.app.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowDialog

/**
 * TEST-0300 — CR-195 0.3.0: el idioma elegido a mano («Cambiar idioma») se
 * guarda en la app, solo acepta español e inglés, y sin elección previa la app
 * no fija idioma (manda el del teléfono).
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [31])
class LanguagePreferenceTest {
    private val context: Context = ApplicationProvider.getApplicationContext()

    @Test
    fun tags_are_normalized_to_the_two_supported_languages() {
        assertEquals(LanguagePreference.SPANISH, LanguagePreference.normalize("es_MX"))
        assertEquals(LanguagePreference.SPANISH, LanguagePreference.normalize("ES"))
        assertEquals(LanguagePreference.ENGLISH, LanguagePreference.normalize("en-US"))
        assertNull(LanguagePreference.normalize("fr"))
    }

    @Test
    fun without_a_choice_the_phone_language_wins() {
        assertNull(LanguagePreference.stored(context))
    }

    @Test
    fun the_choice_is_saved_and_unsupported_tags_are_ignored() {
        LanguagePreference.save(context, LanguagePreference.ENGLISH)
        assertEquals(LanguagePreference.ENGLISH, LanguagePreference.stored(context))
        LanguagePreference.save(context, "fr")
        assertNull(LanguagePreference.stored(context))
    }

    @Test
    fun the_picker_shows_both_languages_and_keeps_the_choice() {
        LanguagePreference.save(context, LanguagePreference.SPANISH)
        val activity = Robolectric.buildActivity(AppCompatActivity::class.java).setup().get()
        LanguagePreference.showPicker(activity)
        val dialog = ShadowDialog.getLatestDialog()
        assertTrue(dialog.isShowing)
        val group = dialog.findViewById<RadioGroup>(R.id.language_group)
        assertEquals(2, group.childCount)
        group.check(R.id.language_english_option)
        assertEquals(LanguagePreference.ENGLISH, LanguagePreference.stored(activity))
    }
}
