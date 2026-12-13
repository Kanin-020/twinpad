package com.twinpad.android.app.stream

import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * TEST-0294 — verifies SPEC-003 §11 R3 (CR-188): el decoder Android aplaza la
 * presentación como máximo un hueco y nunca acumula retraso. Con el ancla por
 * delante del reloj el buffer se presenta ya y el ancla vuelve al presente.
 */
class VideoPresentationPolicyTest {
    private val slotNs = 16_666_667L

    @Test
    fun first_buffer_presents_now() {
        assertEquals(1_000L, VideoPresentationPolicy.targetPresentationNs(1_000L, 0L, slotNs))
    }

    @Test
    fun two_buffers_in_the_same_instant_use_one_slot() {
        val first = VideoPresentationPolicy.targetPresentationNs(1_000L, 0L, slotNs)
        val anchor = first
        val second = VideoPresentationPolicy.targetPresentationNs(1_000L, anchor, slotNs)
        assertEquals(1_000L, first)
        assertEquals(1_000L + slotNs, second)
    }

    @Test
    fun on_time_buffer_presents_now_without_deferring() {
        val lastPresentNs = 1_000L
        assertEquals(
            lastPresentNs + slotNs,
            VideoPresentationPolicy.targetPresentationNs(lastPresentNs + slotNs, lastPresentNs, slotNs),
        )
    }

    @Test
    fun anchor_ahead_of_the_clock_does_not_chain() {
        val nowNs = 1_000L
        val lastPresentNs = nowNs + slotNs
        assertEquals(nowNs, VideoPresentationPolicy.targetPresentationNs(nowNs, lastPresentNs, slotNs))
    }

    @Test
    fun burst_that_leaves_the_anchor_several_slots_ahead_resyncs() {
        val nowNs = 5_000_000L
        val lastPresentNs = nowNs + 4 * slotNs
        assertEquals(nowNs, VideoPresentationPolicy.targetPresentationNs(nowNs, lastPresentNs, slotNs))
    }

    @Test
    fun zero_slot_never_defers() {
        assertEquals(2_000L, VideoPresentationPolicy.targetPresentationNs(2_000L, 1_000L, 0L))
    }
}
