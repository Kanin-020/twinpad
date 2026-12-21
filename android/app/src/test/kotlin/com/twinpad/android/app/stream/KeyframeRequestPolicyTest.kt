package com.twinpad.android.app.stream

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** TEST-0335 (CR-225): el pedido de IDR del decodificador se limita a uno
 * por segundo; el primero siempre pasa. */
class KeyframeRequestPolicyTest {
    @Test
    fun first_request_passes_and_repeats_are_throttled() {
        val policy = KeyframeRequestPolicy()
        assertTrue(policy.shouldRequest(5_000L))
        assertFalse(policy.shouldRequest(5_500L))
        assertFalse(policy.shouldRequest(5_999L))
        assertTrue(policy.shouldRequest(6_000L))
        assertFalse(policy.shouldRequest(6_500L))
        assertTrue(policy.shouldRequest(7_000L))
    }
}
