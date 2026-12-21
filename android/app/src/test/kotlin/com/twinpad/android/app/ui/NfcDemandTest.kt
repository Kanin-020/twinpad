package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Test

class NfcDemandTest {
    // TEST-0308 (CR-200): RetroArch también consume `amiibo_tag`; otros hosts
    // no encienden el lector NFC hasta que tengan un consumidor.
    @Test
    fun nfc_is_enabled_for_cemu_and_retroarch_only() {
        assertEquals(true, nfcGameSelected("cemu"))
        assertEquals(true, nfcGameSelected("retroarch"))
        assertEquals(false, nfcGameSelected("dusklight"))
        assertEquals(false, nfcGameSelected("eden-duo"))
        assertEquals(false, nfcGameSelected(null))
    }
}
