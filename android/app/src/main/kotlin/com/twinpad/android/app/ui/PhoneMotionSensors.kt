package com.twinpad.android.app.ui

import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.Handler
import android.os.HandlerThread
import android.os.Looper
import android.view.Display
import android.view.Surface
import com.twinpad.android.app.wire.MotionInput

/**
 * Sensores del teléfono usados como gyro del perfil y monitor de orientación.
 * Vive fuera de [PairingActivity] (límite de tamaño de clase, detekt): la
 * Activity registra/desregistra estos listeners en onResume/onPause.
 *
 * Acelerómetro y giroscopio corren en un hilo propio, sin batching, y cada
 * evento se entrega al hilo principal con una sola entrega pendiente: el hilo
 * principal dibuja el video y antes retrasaba las muestras (ráfagas y saltos).
 */
internal class PhoneMotionSensors(
    private val sensorManager: SensorManager,
    private val display: () -> Display,
    private val onMotion: (MotionInput?) -> Unit,
    private val onOrientationTurns: (List<Int>) -> Unit,
) {
    private val rotationVector: Sensor? = sensorManager.getDefaultSensor(Sensor.TYPE_ROTATION_VECTOR)
    private val orientationMatrix = FloatArray(9)
    private val orientationAngles = FloatArray(3)

    /** Gyro del perfil: aceleración + giroscopio con su propio estado. */
    private val motionController =
        ProfileGyroController { sample -> deliverMotion(sample) }

    private val accelerationListener =
        sensorListener { values, timestamp -> motionController.updateAcceleration(values, timestamp) }
    private val gyroscopeListener =
        sensorListener { values, timestamp -> motionController.updateGyroscope(values, timestamp) }
    private val orientationListener =
        object : SensorEventListener {
            override fun onSensorChanged(event: SensorEvent) {
                SensorManager.getRotationMatrixFromVector(orientationMatrix, event.values)
                remapOrientationMatrix(orientationMatrix, display().rotation)
                SensorManager.getOrientation(orientationMatrix, orientationAngles)
                onOrientationTurns(GyroOrientationMapper.toScreenTurns(orientationAngles))
            }

            override fun onAccuracyChanged(
                sensor: Sensor?,
                accuracy: Int,
            ) = Unit
        }

    /** Hilo de los sensores inerciales; se crea en [start] y muere en [stop]. */
    private var sensorThread: HandlerThread? = null

    private val mainHandler = Handler(Looper.getMainLooper())
    private val deliveryLock = Any()
    private var pendingSample: MotionInput? = null
    private var deliveryPosted = false
    private val delivery =
        Runnable {
            val sample: MotionInput?
            synchronized(deliveryLock) {
                sample = pendingSample
                deliveryPosted = false
            }
            onMotion(sample)
        }

    fun start() {
        motionController.reset()
        // Un onResume sin onPause previo no debe dejar el hilo anterior vivo.
        sensorThread?.quitSafely()
        val thread = HandlerThread("twinpad-sensors").also { it.start() }
        sensorThread = thread
        val handler = Handler(thread.looper)
        registerSensor(rotationVector, orientationListener, null)
        registerSensor(sensorManager.getDefaultSensor(Sensor.TYPE_ACCELEROMETER), accelerationListener, handler)
        registerSensor(sensorManager.getDefaultSensor(Sensor.TYPE_GYROSCOPE), gyroscopeListener, handler)
    }

    fun stop() {
        sensorManager.unregisterListener(accelerationListener)
        sensorManager.unregisterListener(gyroscopeListener)
        sensorManager.unregisterListener(orientationListener)
        motionController.reset()
        sensorThread?.quitSafely()
        sensorThread = null
    }

    /**
     * Entrega la muestra al hilo principal. Si llegan varias antes de que el
     * hilo principal atienda, gana la última: no se acumulan muestras viejas.
     */
    private fun deliverMotion(sample: MotionInput?) {
        synchronized(deliveryLock) {
            pendingSample = sample
            if (deliveryPosted) return
            deliveryPosted = true
        }
        mainHandler.post(delivery)
    }

    /**
     * Registra el listener solo si el sensor existe. Con [handler] nulo corre en
     * el hilo principal (el monitor de orientación solo pinta la UI); con
     * [handler] usa ese hilo y sin batching, porque el HAL entregaba las
     * muestras en ráfagas de 20 ms.
     */
    private fun registerSensor(
        sensor: Sensor?,
        listener: SensorEventListener,
        handler: Handler?,
    ) {
        if (sensor == null) return
        if (handler == null) {
            sensorManager.registerListener(listener, sensor, SensorManager.SENSOR_DELAY_GAME)
        } else {
            sensorManager.registerListener(listener, sensor, SensorManager.SENSOR_DELAY_GAME, 0, handler)
        }
    }
}

/** Listener de sensor que solo reenvía valores y marca de tiempo; la precisión no se usa. */
private fun sensorListener(onValues: (FloatArray, Long) -> Unit): SensorEventListener =
    object : SensorEventListener {
        override fun onSensorChanged(event: SensorEvent) {
            onValues(event.values, event.timestamp)
        }

        override fun onAccuracyChanged(
            sensor: Sensor?,
            accuracy: Int,
        ) = Unit
    }

/** Reorienta la referencia de ejes del sensor para que siga las coordenadas visibles de la pantalla. */
internal fun remapOrientationMatrix(
    matrix: FloatArray,
    displayRotation: Int,
) {
    val (xAxis, yAxis) =
        when (displayRotation) {
            Surface.ROTATION_90 -> SensorManager.AXIS_Y to SensorManager.AXIS_MINUS_X
            Surface.ROTATION_180 -> SensorManager.AXIS_MINUS_X to SensorManager.AXIS_MINUS_Y
            Surface.ROTATION_270 -> SensorManager.AXIS_MINUS_Y to SensorManager.AXIS_X
            else -> SensorManager.AXIS_X to SensorManager.AXIS_Y
        }
    val remapped = FloatArray(matrix.size)
    if (SensorManager.remapCoordinateSystem(matrix, xAxis, yAxis, remapped)) {
        remapped.copyInto(matrix)
    }
}
