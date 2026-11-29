package com.twinpad.android.app.wire

import com.twinpad.android.app.core.PairingError
import com.twinpad.android.app.core.PairingException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.longOrNull
import java.util.Base64

/**
 * Versión del protocolo (SPEC-001 R1).
 */
const val SCHEMA: String = "twinpad.v1"

/** Longitud en bytes de nonces y proofs (SPEC-001 §4.2). */
private const val NONCE_BYTES: Int = ProtocolConstants.NONCE_BYTES

/** Longitud en bytes del session_id (SPEC-001 §4.2). */
private const val SESSION_ID_BYTES: Int = ProtocolConstants.SESSION_ID_BYTES

/** Largo máximo del campo message de pair_error (SPEC-001 §4.2). */
private const val MAX_ERROR_MESSAGE_LEN: Int = 200

/** Largo máximo de `device_name` del pair_ack (CR-168, SPEC-001 §4.2). */
private const val MAX_DEVICE_NAME_CHARS: Int = 64

/**
 * Mensajes del Handshake — contrato exacto de SPEC-001 §4.2.
 */
sealed class HandshakeMessage {
    /** app → servidor: apertura del Handshake con el token del QR. */
    data class Request(val schema: String, val token: String) : HandshakeMessage()

    /** servidor → app: nonce del servidor. */
    data class Challenge(val nonceS: String) : HandshakeMessage()

    /** app → servidor: prueba de conocimiento del token. */
    data class Proof(val nonceC: String, val proof: String) : HandshakeMessage()

    /** servidor → app: Handshake exitoso. CR-168: `deviceName` es el nombre
     * del PC (`device_name` opcional del wire); null si el servidor no lo
     * conoce. */
    data class Ack(val sessionId: String, val deviceName: String? = null) : HandshakeMessage()

    /** servidor → app: rechazo con código E1–E5. */
    data class Error(val code: String, val message: String) : HandshakeMessage()

    /** servidor → app: latido de sesión (SPEC-001 §4.3 HB1, CR-055). */
    data class Ping(val t: Long) : HandshakeMessage()

    /** app → servidor: respuesta al latido (SPEC-001 §4.3 HB2, CR-055). */
    data class Pong(val t: Long) : HandshakeMessage()

    /** app → servidor: reanudación de la sesión retenida (CR-056, §8.2).
     * El proof cubre el dominio fijo §4.2 con la session_key ORIGINAL. */
    data class Resume(val sessionId: String, val nonceC: String, val proof: String) : HandshakeMessage()

    /** app → servidor: revoca la vinculación guardada (CR-102, SPEC-001 §8.3).
     * Se envía sola en un socket nuevo; el proof cubre `"twinpad.v1 revoke"`. */
    data class Revoke(val sessionId: String, val proof: String) : HandshakeMessage()
}

/**
 * Codificador/decodificador NDJSON de [HandshakeMessage].
 * Decode estricto: `type` desconocido, campo faltante/extra o longitud
 * inválida → E4 (SPEC-001 §9); encode nunca falla para mensajes válidos.
 */
object HandshakeCodec {
    private val json = Json

    fun encode(msg: HandshakeMessage): String =
        when (msg) {
            is HandshakeMessage.Request ->
                """{"type":"pair_request","schema":"${msg.schema}","token":"${msg.token}"}"""
            is HandshakeMessage.Challenge ->
                """{"type":"pair_challenge","nonce_s":"${msg.nonceS}"}"""
            is HandshakeMessage.Proof ->
                """{"type":"pair_proof","nonce_c":"${msg.nonceC}","proof":"${msg.proof}"}"""
            is HandshakeMessage.Ack ->
                buildString {
                    append("{\"type\":\"pair_ack\",\"session_id\":\"")
                    append(msg.sessionId).append('"')
                    msg.deviceName?.let { append(",\"device_name\":").append(JsonPrimitive(it)) }
                    append('}')
                }
            is HandshakeMessage.Error ->
                // JsonPrimitive.toString() emite el literal JSON escapado con comillas.
                """{"type":"pair_error","code":"${msg.code}","message":${JsonPrimitive(msg.message)}}"""
            is HandshakeMessage.Ping ->
                """{"type":"ping","t":${msg.t}}"""
            is HandshakeMessage.Pong ->
                """{"type":"pong","t":${msg.t}}"""
            is HandshakeMessage.Resume ->
                """{"type":"pair_resume","session_id":"${msg.sessionId}",""" +
                    "\"nonce_c\":\"${msg.nonceC}\",\"proof\":\"${msg.proof}\"}"
            is HandshakeMessage.Revoke ->
                """{"type":"pair_revoke","session_id":"${msg.sessionId}","proof":"${msg.proof}"}"""
        }

    fun decode(line: String): HandshakeMessage {
        val obj: JsonObject =
            try {
                json.parseToJsonElement(line).jsonObject
            } catch (e: IllegalArgumentException) {
                throw PairingException(PairingError.InvalidResponse, e)
            }
        return when (val type = obj.stringField("type")) {
            "pair_request" -> decodeRequest(obj)
            "pair_challenge" -> decodeChallenge(obj)
            "pair_proof" -> decodeProof(obj)
            "pair_ack" -> decodeAck(obj)
            "pair_error" -> decodeError(obj)
            "ping" -> HandshakeMessage.Ping(decodeHeartbeatCounter(obj))
            "pong" -> HandshakeMessage.Pong(decodeHeartbeatCounter(obj))
            "pair_resume" -> decodeResume(obj)
            "pair_revoke" -> decodeRevoke(obj)
            else -> throw unknownType(type)
        }
    }

    /** CR-055: `t` del heartbeat — entero no negativo (contador de pings). */
    private fun decodeHeartbeatCounter(obj: JsonObject): Long {
        val element = obj["t"] as? JsonPrimitive ?: throw PairingException(PairingError.InvalidResponse)
        val value = element.longOrNull ?: throw PairingException(PairingError.InvalidResponse)
        if (value < 0) throw PairingException(PairingError.InvalidResponse)
        return value
    }

    private fun decodeRequest(obj: JsonObject): HandshakeMessage.Request {
        val schema = obj.stringField("schema")
        val token = obj.stringField("token").also { expectLen(it, NONCE_BYTES) }
        if (schema != SCHEMA) throw PairingException(PairingError.InvalidResponse)
        return HandshakeMessage.Request(schema, token)
    }

    private fun decodeChallenge(obj: JsonObject): HandshakeMessage.Challenge =
        HandshakeMessage.Challenge(obj.stringField("nonce_s").also { expectLen(it, NONCE_BYTES) })

    private fun decodeProof(obj: JsonObject): HandshakeMessage.Proof {
        val nonceC = obj.stringField("nonce_c").also { expectLen(it, NONCE_BYTES) }
        val proof = obj.stringField("proof").also { expectLen(it, NONCE_BYTES) }
        return HandshakeMessage.Proof(nonceC, proof)
    }

    private fun decodeAck(obj: JsonObject): HandshakeMessage.Ack {
        val sessionId = obj.stringField("session_id").also { expectLen(it, SESSION_ID_BYTES) }
        // CR-168 (SPEC-001 §4.2): nombre del PC opcional, 1–64 caracteres sin
        // controles; un nombre inválido invalida la línea (E4), como el resto.
        val name = obj.optionalStringField("device_name")?.also { expectDeviceName(it) }
        return HandshakeMessage.Ack(sessionId, name)
    }

    private fun expectDeviceName(value: String) {
        val invalid =
            value != value.trim() ||
                value.isEmpty() ||
                value.length > MAX_DEVICE_NAME_CHARS ||
                value.any { it.isISOControl() }
        if (invalid) throw PairingException(PairingError.InvalidResponse)
    }

    /** CR-056 (§4.2): session_id 16 B + nonce/proof 32 B (decode estricto). */
    private fun decodeResume(obj: JsonObject): HandshakeMessage.Resume {
        val sessionId = obj.stringField("session_id").also { expectLen(it, SESSION_ID_BYTES) }
        val nonceC = obj.stringField("nonce_c").also { expectLen(it, NONCE_BYTES) }
        val proof = obj.stringField("proof").also { expectLen(it, NONCE_BYTES) }
        return HandshakeMessage.Resume(sessionId, nonceC, proof)
    }

    /** CR-102 (§4.2): session_id 16 B + proof 32 B (decode estricto). */
    private fun decodeRevoke(obj: JsonObject): HandshakeMessage.Revoke {
        val sessionId = obj.stringField("session_id").also { expectLen(it, SESSION_ID_BYTES) }
        val proof = obj.stringField("proof").also { expectLen(it, NONCE_BYTES) }
        return HandshakeMessage.Revoke(sessionId, proof)
    }

    private fun decodeError(obj: JsonObject): HandshakeMessage.Error {
        val code = obj.stringField("code")
        if (code !in setOf("E1", "E2", "E3", "E4", "E5")) {
            throw PairingException(PairingError.InvalidResponse)
        }
        val message = obj.stringField("message")
        if (message.isEmpty() || message.length > MAX_ERROR_MESSAGE_LEN) {
            throw PairingException(PairingError.InvalidResponse)
        }
        return HandshakeMessage.Error(code, message)
    }

    @Suppress("UNUSED_PARAMETER")
    private fun unknownType(type: String): PairingException = PairingException(PairingError.InvalidResponse)

    /** Campo opcional (CR-168): ausente → null; de otro tipo → E4. */
    private fun JsonObject.optionalStringField(name: String): String? {
        val element = this[name] ?: return null
        val primitive = element as? JsonPrimitive
        if (primitive == null || !primitive.isString) {
            throw PairingException(PairingError.InvalidResponse)
        }
        return primitive.content
    }

    private fun JsonObject.stringField(name: String): String =
        (this[name] as? JsonPrimitive)?.takeIf { !it.isString || it.content.isNotEmpty() }
            ?.content
            ?: throw PairingException(PairingError.InvalidResponse)

    private fun expectLen(
        value: String,
        bytes: Int,
    ) {
        val decoded =
            try {
                Base64.getUrlDecoder().decode(value)
            } catch (e: IllegalArgumentException) {
                throw PairingException(PairingError.InvalidResponse, e)
            }
        if (decoded.size != bytes) throw PairingException(PairingError.InvalidResponse)
    }
}
