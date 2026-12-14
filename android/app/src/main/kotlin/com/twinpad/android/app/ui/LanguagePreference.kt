package com.twinpad.android.app.ui

import android.app.Dialog
import android.content.Context
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.view.LayoutInflater
import android.widget.Button
import android.widget.RadioGroup
import androidx.appcompat.app.AppCompatActivity
import com.twinpad.android.app.R
import java.util.Locale

/**
 * Idioma de la app elegido a mano (CR-195 0.3.0).
 *
 * Sin elección manda el teléfono: `values/` es español y `values-en/` inglés.
 * Aquí solo se guarda una elección explícita y se aplica con AppCompat, así que
 * la app sigue al teléfono hasta que el usuario elige otro idioma.
 */
internal object LanguagePreference {
    private const val FILE = "twinpad_language"
    private const val KEY = "tag"

    /** Etiqueta del español. */
    internal const val SPANISH = "es"

    /** Etiqueta del inglés. */
    internal const val ENGLISH = "en"

    private val SUPPORTED = listOf(SPANISH, ENGLISH)

    /** Etiqueta guardada, o `null` si no hay elección o no es una soportada. */
    fun stored(context: Context): String? =
        context
            .getSharedPreferences(FILE, Context.MODE_PRIVATE)
            .getString(KEY, null)
            ?.let { normalize(it) }

    /** Guarda la elección del usuario. */
    fun save(
        context: Context,
        tag: String,
    ) {
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).edit().putString(KEY, tag).apply()
    }

    /** `es_MX`/`ES` → `es`; fuera de la lista, `null`. */
    fun normalize(tag: String): String? {
        val prefix = tag.substringBefore('-').substringBefore('_').lowercase()
        return prefix.takeIf { it in SUPPORTED }
    }

    /**
     * Contexto con el idioma guardado ya aplicado (lo usan `attachBaseContext`
     * de la app y de la actividad). Sin elección devuelve el contexto tal cual
     * y manda el idioma del teléfono.
     */
    fun wrap(base: Context): Context {
        val tag = stored(base) ?: return base
        val locale = Locale.forLanguageTag(tag)
        Locale.setDefault(locale)
        val configuration = Configuration(base.resources.configuration)
        configuration.setLocale(locale)
        return base.createConfigurationContext(configuration)
    }

    /**
     * «Cambiar idioma»: popup con las reglas de DESIGN.md
     * (`res/layout/dialog_language.xml`), no el diálogo del sistema. Cada
     * idioma se nombra en su propio idioma en las dos traducciones.
     * El panel siempre es 16:9 ([sizeWindow]).
     */
    fun showPicker(activity: AppCompatActivity) {
        val dialog = Dialog(activity, R.style.Theme_Twinpad_Dialog)
        val view = LayoutInflater.from(activity).inflate(R.layout.dialog_language, null)
        dialog.setContentView(view)
        dialog.window?.setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
        val group = view.findViewById<RadioGroup>(R.id.language_group)
        val optionIds = listOf(R.id.language_spanish_option, R.id.language_english_option)
        // Sin elección guardada se marca el idioma que muestra la app ahora.
        val current = stored(activity) ?: normalize(activity.resources.configuration.locales[0].language)
        val currentIndex = SUPPORTED.indexOf(current)
        if (currentIndex >= 0) group.check(optionIds[currentIndex])
        group.setOnCheckedChangeListener { _, checkedId ->
            val index = optionIds.indexOf(checkedId)
            if (index < 0) return@setOnCheckedChangeListener
            val tag = SUPPORTED[index]
            save(activity, tag)
            dialog.dismiss()
            // Android 16 ignora setApplicationLocales sin localeConfig; la
            // actividad se recrea con el idioma guardado en attachBaseContext.
            activity.recreate()
        }
        view.findViewById<Button>(R.id.language_cancel).setOnClickListener { dialog.dismiss() }
        // setOnShowListener: el tema del diálogo reajusta el ancho al mostrarse.
        dialog.setOnShowListener { sizeWindow(dialog, activity) }
        dialog.show()
    }

    /** Panel 16:9 que cabe en la pantalla: manda el ancho, salvo que el alto se pase. */
    private fun sizeWindow(
        dialog: Dialog,
        activity: AppCompatActivity,
    ) {
        val metrics = activity.resources.displayMetrics
        var width = (metrics.widthPixels * WIDTH_FRACTION).toInt()
        var height = width * ASPECT_HEIGHT / ASPECT_WIDTH
        val maxHeight = (metrics.heightPixels * HEIGHT_FRACTION).toInt()
        if (height > maxHeight) {
            height = maxHeight
            width = height * ASPECT_WIDTH / ASPECT_HEIGHT
        }
        dialog.window?.setLayout(width, height)
    }

    private const val ASPECT_WIDTH = 16
    private const val ASPECT_HEIGHT = 9
    private const val WIDTH_FRACTION = 0.62f
    private const val HEIGHT_FRACTION = 0.8f
}
