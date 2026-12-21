package com.twinpad.android.app.ui

import androidx.core.view.GravityCompat
import androidx.drawerlayout.widget.DrawerLayout
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.google.android.material.slider.Slider
import com.twinpad.android.app.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** TEST-061 — verifies SPEC-002 drawer order, scrolling, and preference persistence. */
@RunWith(AndroidJUnit4::class)
class SettingsDrawerTest {
    @Test
    fun settings_sections_and_controls_follow_the_requested_order() {
        val scenario = ActivityScenario.launch(PairingActivity::class.java)
        try {
            // El drawer debe estar abierto para medir el ancho real de las filas.
            scenario.onActivity { activity ->
                activity.findViewById<DrawerLayout>(R.id.settings_drawer)
                    .openDrawer(GravityCompat.START)
            }
            InstrumentationRegistry.getInstrumentation().waitForIdleSync()
            scenario.onActivity { activity ->
                val drawerContent =
                    activity.findViewById<androidx.core.widget.NestedScrollView>(R.id.drawer_scroll)
                        .getChildAt(0) as android.view.ViewGroup

                fun position(viewId: Int): Int =
                    drawerContent.indexOfChild(activity.findViewById(viewId))
                        .also { assertTrue("View $viewId should be present", it >= 0) }

                fun text(viewId: Int): String {
                    return activity.findViewById<android.widget.TextView>(viewId).text.toString()
                }

                // CR-212/CR-213: sin secciones de Resolución ni Escalado;
                // «Ajustes de transmisión» queda debajo de HUD y el slider
                // de 4 niveles sustituye a los tres interruptores retirados.
                val sectionTitles =
                    listOf(
                        R.string.settings_gamepad,
                        R.string.settings_controls,
                        R.string.settings_hud,
                        R.string.settings_title,
                        R.string.settings_debug,
                    )
                val titlePositions =
                    sectionTitles.map { titleId ->
                        val title = activity.getString(titleId)
                        (0 until drawerContent.childCount).firstOrNull { index ->
                            (drawerContent.getChildAt(index) as? android.widget.TextView)
                                ?.text
                                ?.toString() == title
                        } ?: error("Missing drawer section: $title")
                    }
                assertTrue(
                    "Sections should be ordered Gamepad, Controls, HUD, Streaming settings, Debug",
                    titlePositions.zipWithNext().all { (first, second) -> first < second },
                )

                val gamepadItems =
                    listOf(
                        R.id.audio_volume_seek,
                        R.id.switch_nfc_send,
                        R.id.switch_microphone_stream,
                        R.id.switch_camera_stream,
                    ).map(::position)
                assertTrue(
                    "Gamepad items should be Volume, NFC, Micrófono, Cámara",
                    gamepadItems.first() > titlePositions[0] &&
                        gamepadItems.last() < titlePositions[1] &&
                        gamepadItems.zipWithNext().all { (first, second) -> first < second },
                )
                assertEquals(activity.getString(R.string.settings_audio), text(R.id.audio_volume_label))
                assertEquals(activity.getString(R.string.settings_nfc_send), text(R.id.switch_nfc_send))
                assertEquals(
                    activity.getString(R.string.settings_microphone_stream),
                    text(R.id.switch_microphone_stream),
                )
                assertEquals(activity.getString(R.string.settings_camera_stream), text(R.id.switch_camera_stream))

                val controlItems =
                    listOf(
                        R.id.switch_show_controls,
                        R.id.distribution_group,
                        R.id.btn_touch_profiles,
                        R.id.btn_gamepad_mapper,
                    ).map(::position)
                assertTrue(
                    "Controls should be Mostrar botones, Distribución, touch remap, physical remap",
                    controlItems.first() > titlePositions[1] &&
                        controlItems.last() < titlePositions[2] &&
                        controlItems.zipWithNext().all { (first, second) -> first < second },
                )
                assertEquals(
                    activity.getString(R.string.settings_show_controls),
                    text(R.id.switch_show_controls),
                )
                assertEquals(
                    activity.getString(R.string.settings_distribution_twinpad),
                    text(R.id.distribution_twinpad),
                )
                assertEquals(
                    activity.getString(R.string.settings_touch_controls),
                    text(R.id.touch_controls_label),
                )
                assertEquals(activity.getString(R.string.settings_touch_profiles), text(R.id.btn_touch_profiles))
                assertEquals(
                    activity.getString(R.string.settings_physical_controls),
                    text(R.id.physical_controls_label),
                )
                assertEquals(
                    activity.getString(R.string.settings_gamepad_mapper_action),
                    text(R.id.btn_gamepad_mapper),
                )
                assertTrue(
                    "Physical remap stays enabled to warn when no gamepad is connected",
                    activity.findViewById<android.view.View>(R.id.btn_gamepad_mapper).isEnabled,
                )

                val hudItems =
                    listOf(
                        R.id.metrics_level_label,
                        R.id.metrics_level_seek,
                        R.id.metrics_level_value,
                        R.id.switch_metrics_slider,
                    ).map(::position)
                assertTrue(
                    "HUD should show the 4-level slider before the metrics sheet switch",
                    hudItems.first() > titlePositions[2] &&
                        hudItems.last() < titlePositions[3] &&
                        hudItems.zipWithNext().all { (first, second) -> first < second },
                )
                assertEquals(
                    activity.getString(R.string.settings_metrics_level),
                    text(R.id.metrics_level_label),
                )
                val levelSlider = activity.findViewById<Slider>(R.id.metrics_level_seek)
                assertEquals(0f, levelSlider.valueFrom)
                assertEquals(3f, levelSlider.valueTo)
                assertEquals(1f, levelSlider.stepSize)

                val transportItems =
                    listOf(R.id.transport_group, R.id.transport_warning).map(::position)
                assertTrue(
                    "Streaming settings should sit below HUD and before Debug",
                    transportItems.first() > titlePositions[3] &&
                        transportItems.last() < titlePositions[4],
                )

                val switchIds =
                    listOf(
                        R.id.switch_nfc_send,
                        R.id.switch_microphone_stream,
                        R.id.switch_camera_stream,
                        R.id.switch_show_controls,
                        R.id.switch_metrics_slider,
                        R.id.switch_show_gyro_monitor,
                    )
                val contentWidth =
                    drawerContent.width - drawerContent.paddingLeft - drawerContent.paddingRight
                assertTrue("Drawer content should be laid out", contentWidth > 0)
                assertTrue(
                    "Every switch should span the drawer width so their toggles align",
                    switchIds.all { viewId ->
                        activity.findViewById<android.view.View>(viewId).width == contentWidth
                    },
                )
            }
        } finally {
            scenario.close()
        }
    }

    @Test
    fun saved_stream_and_volume_settings_survive_store_reload() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val store = AndroidSettingsStore(context)
        val original = store.load()
        // CR-205: resolución y escalado ya no se persisten; el test cubre lo
        // que el store aún conserva (volumen, HUD…).
        val updated = original.copy(audioVolumePercent = 42)
        try {
            store.save(updated)
            assertEquals(updated, store.load())
        } finally {
            store.save(original)
        }
    }

    @Test
    fun settings_drawer_scrolls_to_lower_controls() {
        val scenario = ActivityScenario.launch(PairingActivity::class.java)
        try {
            scenario.onActivity { activity ->
                val drawer = activity.findViewById<DrawerLayout>(R.id.settings_drawer)
                drawer.openDrawer(GravityCompat.START)
            }
            InstrumentationRegistry.getInstrumentation().waitForIdleSync()
            scenario.onActivity { activity ->
                // El contenedor `settings_drawer_content` aloja la navegación y el
                // formulario; el desplazamiento vive en el NestedScrollView incluido.
                val scroll =
                    activity.findViewById<androidx.core.widget.NestedScrollView>(R.id.drawer_scroll)
                val drawerContent = scroll.getChildAt(0)
                assertTrue(
                    "Drawer content should exceed its viewport",
                    drawerContent.height > scroll.height,
                )
                assertTrue(
                    "Drawer should scroll to the bottom controls",
                    scroll.fullScroll(android.view.View.FOCUS_DOWN),
                )
                val closeButton = activity.findViewById<android.view.View>(R.id.btn_close_drawer)
                assertTrue(
                    "Close button should be reachable after scrolling",
                    closeButton.bottom <= drawerContent.height,
                )
            }
        } finally {
            scenario.close()
        }
    }
}
