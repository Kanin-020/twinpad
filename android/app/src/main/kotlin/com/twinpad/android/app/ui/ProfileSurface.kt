package com.twinpad.android.app.ui

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.view.LayoutInflater
import android.view.MotionEvent
import android.view.View
import androidx.lifecycle.findViewTreeLifecycleOwner
import androidx.lifecycle.lifecycleScope
import com.twinpad.android.app.hid.PhysicalGamepadAlgo
import com.twinpad.android.app.hid.PhysicalMotion
import com.twinpad.android.app.surface.ControlDistribution
import com.twinpad.android.app.surface.ControlProfile
import com.twinpad.android.app.surface.ControlProfileCodec
import com.twinpad.android.app.surface.ControlProfileStore
import com.twinpad.android.app.surface.EditDrag
import com.twinpad.android.app.surface.NamedControlProfile
import com.twinpad.android.app.surface.ProfileDraft
import com.twinpad.android.app.surface.ProfileException
import com.twinpad.android.app.surface.ProfileLibrary
import com.twinpad.android.app.surface.ProfileMapLayout
import com.twinpad.android.app.surface.applyDistribution
import com.twinpad.android.app.surface.applyDrag
import com.twinpad.android.app.surface.beginDrag
import com.twinpad.android.app.wire.InputReport
import com.twinpad.android.app.wire.MotionInput
import kotlinx.coroutines.launch

/** Touch surface that maps profile gestures to the Twinpad gamepad signature. */
class ProfileSurface(
    context: Context,
    private val onInput: (InputReport) -> Unit,
    private val profileStore: ControlProfileStore = ControlProfileStore(context),
) : View(context) {
    private val gamepadSurface = GamepadSurfaceState()

    /** Mando físico conectado al teléfono (CR-028): su estado se fusiona
     * con la superficie táctil al componer cada reporte (SPEC-004). */
    private val physicalGamepad = PhysicalGamepadAlgo()

    /** Contexto para inflar el layout de mapeo del desarrollador (CR-067). */
    private val layoutContext: Context = context.applicationContext
    private val renderer = ProfileSurfaceRenderer(context)
    private val touchController =
        ProfileTouchController(
            gamepadSurface,
            // CR-028: las emisiones táctiles también pasan por la fusión con
            // el mando físico; mismo camino que las del movimiento.
            { report -> onInput(physicalGamepad.fusedWith(report)) },
        ) { videoContentRect }
    var videoContentRect: VideoContentRect = VideoContentRect(0f, 0f, 1f, 1f)

    /**
     * Oculta solo los botones táctiles. La superficie sigue recibiendo toques
     * para la pantalla DRC (sin esto, ocultar la vista también dejaba de responder).
     */
    var showControls: Boolean = true
        set(value) {
            field = value
            touchController.controlsVisible = value
            invalidate()
        }
    private var motionSample: MotionInput? = null
    private var activeGameId = ""
    private var profileLoadGeneration = 0
    private var library = ProfileLibrary()

    /** Plantilla de solo lectura del layout del desarrollador (CR-067). */
    private var preset: ControlProfile? = null

    var profile: ControlProfile = ControlProfileCodec.defaultProfile()
        private set

    /** Copia en edición (SPEC-008 §6 `S0`, CR-157); `null` = modo normal. */
    var draft: ProfileDraft? = null
        private set

    var selectedControl: Int = -1
        private set
    private var drag: EditDrag? = null

    /** Avisa a la Activity para mostrar/ocultar la barra de edición. */
    var onEditingChanged: ((Boolean) -> Unit)? = null

    /** El layout de mapeo se extrae con el tamaño de la vista: si cambia
     * (p. ej. al llegar a pantalla completa tras cargar), se vuelve a extraer. */
    override fun onSizeChanged(
        w: Int,
        h: Int,
        oldw: Int,
        oldh: Int,
    ) {
        super.onSizeChanged(w, h, oldw, oldh)
        val sized = w > 0 && h > 0
        val resized = w != oldw || h != oldh
        if (sized && resized) {
            preset = null
            loadProfile(activeGameId)
        }
    }

    fun updateMotion(sample: MotionInput?) {
        if (sample == motionSample) return
        motionSample = sample
        gamepadSurface.setMotion(sample)
        emit()
    }

    fun loadProfile(gameId: String) {
        activeGameId = gameId
        val generation = ++profileLoadGeneration
        val scope = viewLifecycleScope() ?: return
        scope.launch {
            profileStore.discardLegacyProfilesOnce()
            val loadedLibrary = profileStore.library()
            if (generation != profileLoadGeneration) return@launch
            library = loadedLibrary
            applyResolvedProfile(gameId)
        }
    }

    /** Recarga la biblioteca tras crear/editar/seleccionar un perfil. */
    fun refreshProfiles() {
        loadProfile(activeGameId)
    }

    private fun applyResolvedProfile(gameId: String) {
        val resolved: NamedControlProfile? = library.resolve(gameId)
        // CR-196: la distribución es una vista; se aplica sobre el perfil
        // resuelto y nunca sobre la vista anterior (idempotente).
        val base = resolved?.toProfile() ?: presetOrFallback()
        baseProfile = base
        profile = applyDistribution(base, distribution)
        invalidate()
    }

    /** CR-067: cadena de perfil — preset del layout o default canónico. */
    private fun presetOrFallback(): ControlProfile {
        preset?.let { return it }
        val extracted =
            try {
                ProfileMapLayout.extract(LayoutInflater.from(layoutContext), width, height)
            } catch (_: ProfileException) {
                // SPEC-008 §9: un layout de mapeo inválido se descarta
                // (sin derribar la superficie) y cae al default.
                null
            }
        val value = extracted ?: ControlProfileCodec.defaultProfile(activeGameId)
        preset = value
        return value
    }

    /**
     * Entra en edición de una copia nombrada (SPEC-008 §6 `S0`): no se emiten
     * inputs táctiles mientras dure y el preset nunca es el destino.
     */
    fun beginEditing(draft: ProfileDraft) {
        touchController.releaseActiveControls(profile)
        this.draft = draft
        selectedControl = -1
        drag = null
        invalidate()
        onEditingChanged?.invoke(true)
    }

    /**
     * Sustituye la biblioteca en memoria tras guardar (`S0` sigue abierto:
     * SPEC-008 §6). Sin edición, re-resuelve el perfil del juego al momento.
     */
    fun applyLibrary(updated: ProfileLibrary) {
        library = updated
        if (draft == null) applyResolvedProfile(activeGameId)
    }

    /** Sale de la edición aplicando el último perfil persistido (§6). */
    fun exitEditing() {
        draft = null
        selectedControl = -1
        drag = null
        applyResolvedProfile(activeGameId)
        invalidate()
        onEditingChanged?.invoke(false)
    }

    /** Perfil resuelto sin la vista de distribución (CR-196). */
    private var baseProfile: ControlProfile? = null

    /** CR-196: distribución de fábrica aplicada a la superficie táctil; el
     * mando físico sigue el mismo criterio de botones de cara. */
    var distribution: ControlDistribution = ControlDistribution.TWINPAD
        private set

    fun setDistribution(value: ControlDistribution) {
        if (value == distribution) return
        distribution = value
        physicalGamepad.nintendoFaceDistribution = value.swapsFaceButtons
        profile = applyDistribution(baseProfile ?: profile, value)
        // CR-211: el mando físico emite de nuevo con el intercambio vigente.
        emit()
        invalidate()
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        val current = draft
        if (current != null) return onEditTouch(event, current)
        val handled = touchController.onTouch(event, this, profile)
        if (handled) invalidate()
        return handled
    }

    /** Edición: selecciona, mueve o redimensiona; nunca toca la ruta HID. */
    private fun onEditTouch(
        event: MotionEvent,
        current: ProfileDraft,
    ): Boolean {
        val nx = event.x / width.coerceAtLeast(1).toFloat()
        val ny = event.y / height.coerceAtLeast(1).toFloat()
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                val started = beginDrag(current, nx, ny)
                drag = started
                selectedControl = started?.index ?: -1
            }
            MotionEvent.ACTION_MOVE -> {
                val active = drag ?: return true
                draft = current.applyDrag(active, nx, ny)
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                drag = null
            }
            else -> return false
        }
        invalidate()
        return true
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val editingDraft = draft
        if (editingDraft != null) {
            renderer.draw(
                DrawArgs(
                    canvas = canvas,
                    profile = ControlProfile(editingDraft.game, editingDraft.controls),
                    state = ProfileRenderState(-1, emptyMap(), emptyMap()),
                    width = width.toFloat(),
                    height = height.toFloat(),
                    showControls = true,
                    selectedControl = selectedControl,
                ),
            )
            return
        }
        renderer.draw(
            DrawArgs(
                canvas = canvas,
                profile = profile,
                state = touchController.renderState(),
                width = width.toFloat(),
                height = height.toFloat(),
                showControls = showControls,
            ),
        )
    }

    /** CR-028: tecla del mando físico en keycode de plataforma. Devuelve
     * `true` solo si el elemento de la Signature cambió. */
    fun onPhysicalKey(
        keyCode: Int,
        pressed: Boolean,
    ): Boolean {
        val changed = physicalGamepad.onKey(keyCode, pressed)
        if (changed) emit()
        return changed
    }

    /** CR-028: ejes y hat del mando físico (valores de `MotionEvent`). */
    fun onPhysicalMotion(motion: PhysicalMotion) {
        physicalGamepad.onMotion(motion)
        emit()
    }

    /** SPEC-011: valores de eje del `MotionEvent` interpretados por el perfil. */
    fun onPhysicalAxes(values: Map<Int, Float>) {
        if (physicalGamepad.onAxes(values)) emit()
    }

    /** SPEC-011: aplica el mapeo del perfil activo al instante. */
    fun setPhysicalMapping(mapping: com.twinpad.android.app.hid.GamepadMapping) {
        physicalGamepad.mapping = mapping
        emit()
    }

    /** CR-028: `true` si el keycode pertenece a la Signature. */
    fun handlesPhysicalKey(keyCode: Int): Boolean = physicalGamepad.handlesKey(keyCode)

    private fun emit() {
        // Snapshot puro: la máquina que deduplica y asigna `seq` (SPEC-004 R2)
        // es la de PairingViewModel; aquí no hay segunda GamepadStateMachine.
        onInput(physicalGamepad.fusedWith(gamepadSurface.snapshot()))
    }

    private fun viewLifecycleScope(): kotlinx.coroutines.CoroutineScope? = findViewTreeLifecycleOwner()?.lifecycleScope
}
