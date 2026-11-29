package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * TEST-0265 — verifies SPEC-002 R28 (CR-158): el monitor de espera del slider
 * solo aparece sin sesión viva, nunca durante un corte fugaz con la sesión
 * enlazada, y su apertura tras perder la sesión queda dentro del margen
 * anti-parpadeo (`null` = conservar el modo vigente).
 */
class MetricsSliderVisibilityTest {
    @Test
    fun `streaming with slider enabled shows the sheet over the video`() {
        assertEquals(SheetMode.SHEET, sheetTarget(SheetMode.HIDDEN, true, true, true))
    }

    @Test
    fun `streaming with slider disabled hides the slider`() {
        assertEquals(SheetMode.HIDDEN, sheetTarget(SheetMode.SHEET, true, false, true))
    }

    @Test
    fun `lost frames with the session alive keep the sheet instead of opening the monitor`() {
        assertEquals(SheetMode.SHEET, sheetTarget(SheetMode.SHEET, false, true, true))
    }

    @Test
    fun `lost frames with the session alive keep the pre-stream monitor`() {
        assertEquals(SheetMode.WAITING, sheetTarget(SheetMode.WAITING, false, true, true))
    }

    @Test
    fun `lost frames with the session alive keep the disabled slider hidden`() {
        assertEquals(SheetMode.HIDDEN, sheetTarget(SheetMode.HIDDEN, false, true, true))
    }

    @Test
    fun `session loss over the video waits for the anti-flicker margin`() {
        assertNull(sheetTarget(SheetMode.SHEET, false, true, false))
    }

    @Test
    fun `session loss without a visible sheet opens the monitor at once`() {
        assertEquals(SheetMode.WAITING, sheetTarget(SheetMode.HIDDEN, false, true, false))
        assertEquals(SheetMode.WAITING, sheetTarget(SheetMode.WAITING, false, true, false))
    }
}
