package com.twinpad.android.app.pairing.network

import android.annotation.SuppressLint
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothSocket
import android.content.Context
import com.twinpad.android.app.wire.ProtocolConstants
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import java.io.BufferedInputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.util.UUID
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Canal de sesión por Bluetooth clásico (SPEC-012, CR-144): solo control e
 * inputs (CR-146).
 *
 * Abre el socket SPP contra el Servidor y lo expone como TCP de loopback:
 * [TcpPairingClient] sigue hablando el MISMO wire NDJSON de SPEC-001 y sus
 * timeouts (E1/HB5) se mantienen intactos, porque el socket local es TCP real.
 * El medio cambia; el formato y el contrato no.
 *
 * El vídeo y el audio exigen sesión LAN (SPEC-003/SPEC-005): este puente no
 * expone ningún canal media, así que sobre BT la Segunda pantalla queda no
 * disponible sin error de Pairing.
 */
class BtSessionBridge(
    private val context: Context,
) {
    companion object {
        /** UUID del servicio SPP publicado por el Servidor (SPEC-012 §3). */
        val SERVICE_UUID: UUID = UUID.fromString("7a3f9c1e-2b44-4d0e-9d55-1f0b6a2c0001")

        /** Host del puente local: el cliente de sesión apunta aquí. */
        const val LOOPBACK: String = "127.0.0.1"

        /** BT-2: el intento se rinde a los 5 s (SPEC-012 R3/§6). */
        val CONNECT_TIMEOUT_MS: Long = ProtocolConstants.CONNECT_TIMEOUT_MS.toLong()

        /** Tamaño de bloque del puente de control (no altera el wire). */
        private const val BUFFER_BYTES: Int = 16 * 1024
    }

    @Volatile
    private var rfcomm: BluetoothSocket? = null

    @Volatile
    private var server: ServerSocket? = null

    @Volatile private var closed = false

    /** CR-150: el enlace SPP sirve la sesión viva; lo observa el aviso del
     * drawer para distinguir una sesión LAN de una sesión por Bluetooth. Es la
     * ÚNICA fuente de verdad del enlace: [isActive] lee este mismo flujo. */
    private val _active = MutableStateFlow(false)
    val active: StateFlow<Boolean> = _active

    /** Cerrojo de escritura al canal BT: cada línea sale completa. */
    private val writeLock = Any()

    /** `true` mientras el enlace SPP está abierto (SPEC-012 R3). */
    val isActive: Boolean
        get() = _active.value

    /**
     * Conecta el canal y deja los listeners de loopback listos. Devuelve el
     * puerto local que [TcpPairingClient] debe usar, o `null` si el enlace no
     * está disponible (BT-2: dispositivo no emparejado, SPP rechazado o timeout).
     */
    @SuppressLint("MissingPermission")
    fun start(btAddr: String): Int? {
        stop()
        closed = false
        val socket = openRfcomm(btAddr)
        val local = socket?.let(::listenLocal)
        if (socket == null || local == null) {
            runCatching { socket?.close() }
            return null // BT-2: sin enlace o sin loop local
        }
        rfcomm = socket
        server = local
        _active.value = true
        Thread({ acceptAndPump(socket, local) }, "twinpad-bt-session").start()
        return local.localPort
    }

    /** Abre y enlaza el SPP; `null` si el dispositivo no está disponible (BT-2). */
    @SuppressLint("MissingPermission")
    private fun openRfcomm(btAddr: String): BluetoothSocket? {
        val socket =
            runCatching {
                val adapter = context.getSystemService(BluetoothManager::class.java)?.adapter
                // Un descubrimiento en curso retrasa (y a veces hace fallar) el
                // SPP: se cancela antes de conectar. Mejor esfuerzo: sin el
                // permiso de escaneo la llamada puede lanzar y el intento sigue.
                runCatching { adapter?.cancelDiscovery() }
                adapter?.getRemoteDevice(btAddr)?.createRfcommSocketToServiceRecord(SERVICE_UUID)
            }.getOrNull() ?: return null
        return if (connect(socket)) {
            socket
        } else {
            runCatching { socket.close() }
            null
        }
    }

    /** Listener de loopback por el que habla [TcpPairingClient] (solo sesión). */
    private fun listenLocal(socket: BluetoothSocket): ServerSocket? =
        runCatching { ServerSocket(0, 1, InetAddress.getByName(LOOPBACK)) }
            .getOrElse {
                runCatching { socket.close() }
                null
            }

    /** Cierra el canal y los listeners locales (Effect.Disconnect / fin de sesión). */
    fun stop() {
        closed = true
        runCatching { server?.close() }
        runCatching { rfcomm?.close() }
        server = null
        rfcomm = null
        _active.value = false
    }

    /** `BluetoothSocket.connect()` no admite timeout: se acota cerrando el
     * socket si no enlaza en [CONNECT_TIMEOUT_MS]. */
    private fun connect(socket: BluetoothSocket): Boolean {
        val done = CountDownLatch(1)
        val ok = AtomicBoolean(false)
        val worker =
            Thread({
                ok.set(runCatching { socket.connect() }.isSuccess)
                done.countDown()
            }, "twinpad-bt-connect")
        worker.start()
        val finished = done.await(CONNECT_TIMEOUT_MS, TimeUnit.MILLISECONDS)
        if (!finished || !ok.get()) {
            runCatching { socket.close() }
            return false
        }
        return true
    }

    /** Acepta la conexión local del cliente de sesión y bombea ambos sentidos. */
    private fun acceptAndPump(
        socket: BluetoothSocket,
        local: ServerSocket,
    ) {
        val client =
            runCatching { local.accept() }.getOrNull()
                ?: run {
                    stop()
                    return
                }
        val toServer =
            Thread(
                { pumpPairingUp(client.getInputStream(), socket.getOutputStream()) },
                "twinpad-bt-up",
            )
        val toPhone =
            Thread(
                { pumpFromServer(socket.getInputStream(), client.getOutputStream()) },
                "twinpad-bt-down",
            )
        toServer.start()
        toPhone.start()
        toServer.join()
        toPhone.join()
        runCatching { client.close() }
        if (!closed) stop()
    }

    /** Control app→Servidor: líneas NDJSON completas, nunca partidas por un frame. */
    private fun pumpPairingUp(
        input: InputStream,
        output: OutputStream,
    ) {
        val buffered = BufferedInputStream(input, BUFFER_BYTES)
        try {
            var unit = BtFrameCodec.read(buffered)
            while (unit != null && !closed) {
                // SPEC-012 R4/BT-5: un frame binario o un byte desconocido se
                // descarta sin cerrar el canal, también en este sentido.
                when (unit) {
                    is BtFrameCodec.Unit.Control -> writeChannel(output, unit.line)
                    BtFrameCodec.Unit.Ignored -> Unit
                }
                unit = BtFrameCodec.read(buffered)
            }
        } catch (e: IOException) {
            // Enlace caído: mismo fin observable que un corte de sesión (BT-3).
        } finally {
            if (!closed) stop()
        }
    }

    /**
     * Servidor→app: entrega las líneas de control y descarta cualquier frame
     * binario (SPEC-012 R4/R7, CR-146). Una longitud fuera de rango cierra el
     * canal (BT-3).
     */
    private fun pumpFromServer(
        input: InputStream,
        pairingOut: OutputStream,
    ) {
        val buffered = BufferedInputStream(input, BUFFER_BYTES)
        try {
            var unit = BtFrameCodec.read(buffered)
            while (unit != null && !closed) {
                when (unit) {
                    is BtFrameCodec.Unit.Control -> {
                        pairingOut.write(unit.line)
                        pairingOut.flush()
                    }
                    BtFrameCodec.Unit.Ignored -> Unit // sin tipo binario definido
                }
                unit = BtFrameCodec.read(buffered)
            }
        } catch (e: IOException) {
            // Enlace caído: mismo fin observable que un corte de sesión (BT-3).
        } finally {
            if (!closed) stop()
        }
    }

    /** Escribe una unidad completa al canal BT bajo el cerrojo de escritura. */
    private fun writeChannel(
        output: OutputStream,
        bytes: ByteArray,
    ) {
        synchronized(writeLock) {
            output.write(bytes)
            output.flush()
        }
    }
}
