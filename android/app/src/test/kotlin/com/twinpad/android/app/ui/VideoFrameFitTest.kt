package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Test

/** TEST-086/TEST-0152 — CR-025/CR-205: la imagen conserva su relación de
 * aspecto con barras dentro del contenedor; la app no ofrece opciones de escalado. */
class VideoFrameFitTest {
    private val epsilon = 1e-5f

    @Test
    fun native_frame_is_centered_with_side_bars_in_a_wider_container() {
        val rect = videoContentRect(4000f, 2000f, 854, 480)

        assertRect(VideoContentRect(0.0552083f, 0f, 0.8895833f, 1f), rect)
    }

    @Test
    fun video_is_centered_with_side_bars_when_container_is_wider_than_4_3() {
        // Contenedor 2:1, video 4:3 → imagen centrada con barras a los lados.
        val rect = videoContentRect(2000f, 1000f, 4, 3)

        assertRect(VideoContentRect(0.1666667f, 0f, 0.6666667f, 1f), rect)
    }

    @Test
    fun video_is_centered_with_top_and_bottom_bars_in_a_taller_container() {
        // Contenedor 1:1, video 16:9 → barras arriba y abajo.
        val rect = videoContentRect(800f, 800f, 1920, 1080)

        assertRect(VideoContentRect(0f, 0.21875f, 1f, 0.5625f), rect)
    }

    @Test
    fun matching_aspect_has_no_bars() {
        val rect = videoContentRect(1280f, 720f, 960, 540)

        assertRect(VideoContentRect(0f, 0f, 1f, 1f), rect)
    }

    @Test
    fun unknown_sizes_fall_back_to_full_container() {
        assertRect(
            VideoContentRect(0f, 0f, 1f, 1f),
            videoContentRect(0f, 500f, 1280, 720),
        )
        assertRect(
            VideoContentRect(0f, 0f, 1f, 1f),
            videoContentRect(1000f, 500f, 0, 0),
        )
    }

    private fun assertRect(
        expected: VideoContentRect,
        actual: VideoContentRect,
    ) {
        assertEquals(expected.left, actual.left, epsilon)
        assertEquals(expected.top, actual.top, epsilon)
        assertEquals(expected.width, actual.width, epsilon)
        assertEquals(expected.height, actual.height, epsilon)
    }
}
