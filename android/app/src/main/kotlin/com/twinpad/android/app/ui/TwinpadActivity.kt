package com.twinpad.android.app.ui

import android.content.Context
import androidx.appcompat.app.AppCompatActivity

/**
 * Base de las actividades de Twinpad.
 *
 * CR-195: aplica el idioma elegido a mano en el cajón de ajustes antes de
 * inflar la pantalla. Sin elección queda el idioma del teléfono.
 */
open class TwinpadActivity : AppCompatActivity() {
    override fun attachBaseContext(newBase: Context) {
        super.attachBaseContext(LanguagePreference.wrap(newBase))
    }
}
