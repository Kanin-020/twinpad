package com.twinpad.android.app.ui

import android.app.Activity
import android.app.Dialog
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.view.LayoutInflater
import android.view.View
import android.view.WindowManager
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.RadioButton
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.GravityCompat
import androidx.drawerlayout.widget.DrawerLayout
import androidx.lifecycle.lifecycleScope
import com.google.android.material.button.MaterialButton
import com.twinpad.android.app.R
import com.twinpad.android.app.surface.ControlProfileStore
import com.twinpad.android.app.surface.NamedControlProfile
import com.twinpad.android.app.surface.NamedProfileCodec
import com.twinpad.android.app.surface.ProfileDraft
import com.twinpad.android.app.surface.ProfileLibrary
import com.twinpad.android.app.surface.ProfileScope
import com.twinpad.android.app.surface.draftFrom
import com.twinpad.android.app.surface.toNamedProfile
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

/** CR-157: crea y cablea el selector de perfiles táctiles de la sesión. */
internal fun AppCompatActivity.bindTouchProfiles(
    surface: () -> ProfileSurface?,
    gameId: () -> String,
): TouchProfileController {
    val controller =
        TouchProfileController(this, lifecycleScope, ControlProfileStore(this), surface, gameId)
    controller.bind()
    return controller
}

/**
 * CR-157: gestión de perfiles táctiles (SPEC-008 §5/§7). El diálogo lista la
 * distribución predeterminada (plantilla de solo lectura) y los perfiles
 * globales y del juego actual, permite elegirlos y abrir el editor; la barra
 * del editor guarda la copia o sale aplicando el último perfil persistido.
 */
internal class TouchProfileController(
    private val activity: Activity,
    private val scope: CoroutineScope,
    private val store: ControlProfileStore,
    private val surface: () -> ProfileSurface?,
    private val gameId: () -> String,
) {
    private var library = ProfileLibrary()
    private var dialog: Dialog? = null
    private lateinit var rows: LinearLayout
    private lateinit var editActive: MaterialButton

    /** Cablea el acceso del drawer y la barra del editor una sola vez. */
    fun bind() {
        activity.findViewById<View>(R.id.btn_touch_profiles)?.setOnClickListener { open() }
        activity.findViewById<View>(R.id.btn_touch_edit_save)?.setOnClickListener { save() }
        activity.findViewById<View>(R.id.btn_touch_edit_exit)?.setOnClickListener { surface()?.exitEditing() }
        surface()?.onEditingChanged = ::renderEditBar
    }

    private fun open() {
        scope.launch {
            library = store.library()
            if (dialog == null) dialog = buildMain()
            renderRows()
            dialog?.show()
            dialog?.let { styleWindow(it, height = null) }
        }
    }

    private fun buildMain(): Dialog {
        val view = LayoutInflater.from(activity).inflate(R.layout.dialog_touch_profiles, null)
        rows = view.findViewById(R.id.touch_profile_rows)
        editActive = view.findViewById(R.id.touch_profile_edit)
        editActive.setOnClickListener { editResolved() }
        view.findViewById<MaterialButton>(R.id.touch_profile_create).setOnClickListener { create() }
        view.findViewById<MaterialButton>(R.id.touch_profile_close).setOnClickListener { dialog?.dismiss() }
        return Dialog(activity).apply {
            setContentView(view)
            setOnDismissListener { dialog = null }
        }
    }

    /** Perfiles aplicables: globales y los del juego actual, con el activo marcado. */
    private fun renderRows() {
        val game = gameId()
        val active = library.resolve(game)
        rows.removeAllViews()
        rows.addView(
            row(
                label = activity.getString(R.string.touch_profiles_default),
                scope = activity.getString(R.string.touch_profiles_default_scope),
                selected = active == null,
                onClick = { choosePreset(game) },
            ),
        )
        library.profiles
            .filter { it.profileScope == ProfileScope.GLOBAL || it.game == game }
            .sortedBy { it.profileScope == ProfileScope.GAME }
            .forEach { profile ->
                rows.addView(
                    row(
                        label = profile.name,
                        scope =
                            activity.getString(
                                if (profile.profileScope == ProfileScope.GLOBAL) {
                                    R.string.touch_profiles_scope_global
                                } else {
                                    R.string.touch_profiles_scope_game
                                },
                            ),
                        selected = profile.name == active?.name,
                        onClick = { choose(profile) },
                        onDelete = { confirmDelete(profile) },
                    ),
                )
            }
        editActive.isEnabled = active != null
    }

    private fun row(
        label: String,
        scope: String,
        selected: Boolean,
        onClick: () -> Unit,
        onDelete: (() -> Unit)? = null,
    ): View {
        val view = LayoutInflater.from(activity).inflate(R.layout.item_touch_profile_row, rows, false)
        view.findViewById<TextView>(R.id.touch_profile_label).text = label
        view.findViewById<TextView>(R.id.touch_profile_scope).text = scope
        view.findViewById<View>(R.id.touch_profile_check).visibility =
            if (selected) View.VISIBLE else View.INVISIBLE
        view.findViewById<MaterialButton>(R.id.touch_profile_delete).apply {
            visibility = if (onDelete == null) View.GONE else View.VISIBLE
            setOnClickListener { onDelete?.invoke() }
        }
        view.setOnClickListener { onClick() }
        return view
    }

    private fun confirmDelete(profile: NamedControlProfile) {
        AlertDialog.Builder(activity)
            .setMessage(activity.getString(R.string.touch_profiles_delete_confirm, profile.name))
            .setNegativeButton(R.string.gamepad_mapper_cancel, null)
            .setPositiveButton(R.string.touch_profiles_delete) { _, _ -> delete(profile) }
            .show()
    }

    private fun delete(profile: NamedControlProfile) {
        scope.launch {
            val updated = store.deleteProfile(profile.name)
            if (updated == null) {
                Toast.makeText(activity, R.string.touch_profiles_error_save, Toast.LENGTH_LONG).show()
                return@launch
            }
            library = updated
            renderRows()
            surface()?.applyLibrary(updated)
        }
    }

    private fun choose(profile: NamedControlProfile) {
        applySelection(
            when (profile.profileScope) {
                ProfileScope.GLOBAL -> library.withGlobalSelection(profile.name)
                ProfileScope.GAME -> library.withGameSelection(profile.game, profile.name)
            },
        )
    }

    /** Elegir la plantilla para el juego evita caer al global activo (R2). */
    private fun choosePreset(game: String) {
        applySelection(
            if (game.isEmpty()) {
                library.withGlobalSelection(null)
            } else {
                library.withGameSelection(game, ProfileLibrary.PRESET_SELECTION)
            },
        )
    }

    private fun applySelection(updated: ProfileLibrary) {
        library = updated
        renderRows()
        scope.launch {
            if (store.save(updated)) {
                surface()?.applyLibrary(updated)
            } else {
                Toast.makeText(activity, R.string.touch_profiles_error_save, Toast.LENGTH_LONG).show()
            }
        }
    }

    private fun editResolved() {
        val resolved = library.resolve(gameId()) ?: return
        startEditing(
            draftFrom(
                source = resolved,
                preset = surface()?.profile ?: return,
                name = resolved.name,
                scope = resolved.profileScope,
                game = resolved.game,
            ),
        )
    }

    private fun create() {
        if (library.profiles.size >= MAX_PROFILES) {
            Toast.makeText(activity, R.string.touch_profiles_error_invalid, Toast.LENGTH_LONG).show()
            return
        }
        val view = LayoutInflater.from(activity).inflate(R.layout.dialog_touch_profile_new, null)
        val input = view.findViewById<EditText>(R.id.touch_profile_name_input)
        val error = view.findViewById<TextView>(R.id.touch_profile_name_error)
        val globalOption = view.findViewById<RadioButton>(R.id.touch_profile_scope_global)
        val gameOption = view.findViewById<RadioButton>(R.id.touch_profile_scope_game)
        val game = gameId()
        gameOption.isEnabled = game.isNotEmpty()
        (if (game.isNotEmpty()) gameOption else globalOption).isChecked = true
        val newDialog = Dialog(activity)
        val create = view.findViewById<MaterialButton>(R.id.touch_profile_new_create)
        create.setOnClickListener {
            val name = input.text?.toString()?.trim().orEmpty()
            val message =
                when {
                    name.isEmpty() -> R.string.touch_profiles_error_empty
                    name.length > NamedProfileCodec.MAX_NAME_CHARS -> R.string.touch_profiles_error_invalid
                    library.containsName(name) -> R.string.touch_profiles_error_duplicate
                    else -> null
                }
            if (message != null) {
                error.setText(message)
                error.visibility = View.VISIBLE
                return@setOnClickListener
            }
            val current = surface() ?: return@setOnClickListener
            val scope = if (gameOption.isChecked) ProfileScope.GAME else ProfileScope.GLOBAL
            newDialog.dismiss()
            startEditing(
                draftFrom(
                    source = null,
                    preset = current.profile,
                    name = name,
                    scope = scope,
                    game = game,
                ),
            )
        }
        view.findViewById<MaterialButton>(R.id.touch_profile_new_cancel).setOnClickListener { newDialog.dismiss() }
        newDialog.setContentView(view)
        newDialog.window?.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE)
        newDialog.show()
        styleWindow(newDialog, height = WindowManager.LayoutParams.WRAP_CONTENT)
        input.requestFocus()
    }

    private fun startEditing(draft: ProfileDraft) {
        val current = surface() ?: return
        (activity.findViewById<DrawerLayout>(R.id.settings_drawer))?.closeDrawer(GravityCompat.START)
        dialog?.dismiss()
        current.beginEditing(draft)
    }

    /** Guardar persiste la copia y la deja elegida para su alcance (§6 `S0`). */
    private fun save() {
        val current = surface() ?: return
        val named = current.draft?.toNamedProfile() ?: return
        if (named.name.isBlank()) {
            Toast.makeText(activity, R.string.touch_profiles_error_empty, Toast.LENGTH_SHORT).show()
            return
        }
        scope.launch {
            val withProfile = store.library().withProfile(named)
            val updated =
                when (named.profileScope) {
                    ProfileScope.GLOBAL -> withProfile.withGlobalSelection(named.name)
                    ProfileScope.GAME -> withProfile.withGameSelection(named.game, named.name)
                }
            if (store.save(updated)) {
                library = updated
                current.applyLibrary(updated)
                Toast.makeText(activity, R.string.touch_profiles_saved, Toast.LENGTH_SHORT).show()
            } else {
                Toast.makeText(activity, R.string.touch_profiles_error_invalid, Toast.LENGTH_LONG).show()
            }
        }
    }

    /** Barra de edición y pista del gesto (SPEC-008 §6 `S0`). */
    private fun renderEditBar(editing: Boolean) {
        activity.findViewById<View>(R.id.touch_edit_bar)?.visibility = if (editing) View.VISIBLE else View.GONE
        activity.findViewById<View>(R.id.touch_edit_hint)?.visibility = if (editing) View.VISIBLE else View.GONE
        activity.findViewById<TextView>(R.id.touch_edit_name)?.text = surface()?.draft?.name.orEmpty()
        if (editing) dialog?.dismiss()
    }

    /** Ancho común y alto fijo de fracción de pantalla o `WRAP_CONTENT`. */
    private fun styleWindow(
        windowOwner: Dialog,
        height: Int?,
    ) {
        val window = windowOwner.window ?: return
        val metrics = activity.resources.displayMetrics
        window.setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
        window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        val params = window.attributes
        params.dimAmount = DIM_AMOUNT
        window.attributes = params
        val margin = (SCREEN_MARGIN_DP * metrics.density).toInt()
        val width = (MAX_WIDTH_DP * metrics.density).toInt().coerceAtMost(metrics.widthPixels - margin)
        val resolvedHeight =
            height ?: (metrics.heightPixels * DB_HEIGHT_FRACTION)
                .toInt()
                .coerceAtMost((DB_MAX_HEIGHT * metrics.density).toInt())
        window.setLayout(width, resolvedHeight)
    }

    private companion object {
        const val DIM_AMOUNT = 0.72f
        const val MAX_WIDTH_DP = 680f
        const val SCREEN_MARGIN_DP = 32f
        const val DB_HEIGHT_FRACTION = 0.8f
        const val DB_MAX_HEIGHT = 680
        const val MAX_PROFILES = 64
    }
}
