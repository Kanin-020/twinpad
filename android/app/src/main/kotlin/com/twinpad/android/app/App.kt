package com.twinpad.android.app

import android.app.Application
import android.content.Context
import com.twinpad.android.app.ui.LanguagePreference

/**
 * Clase de aplicación de Twinpad.
 *
 * CR-195: el idioma elegido a mano en el cajón de ajustes se aplica al
 * contexto desde que arranca el proceso. La actividad lo vuelve a aplicar en
 * su propio `attachBaseContext`.
 */
class App : Application() {
    override fun attachBaseContext(base: Context) {
        super.attachBaseContext(LanguagePreference.wrap(base))
    }
}
