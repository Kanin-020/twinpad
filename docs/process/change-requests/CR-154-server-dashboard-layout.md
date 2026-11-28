# Change Request (CR) — CR-154 — Twinpad

| | |
|---|---|
| ID | CR-154 |
| Title | Página local del Servidor PC: distribución compacta en dashboard de dos zonas |
| Type | `Behavior change` (presentación; mismo contenido) |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `DES-005` |
| Sections | §1 (distribución de la página) |
| Current version → new version | DES-005 `0.5.0 → 0.6.0` |

## 2. Requested change

**Current:**

```text
DES-005 §1: la página de gestión apila las tarjetas —QR, URI, Estado y
Control— en una rejilla que, al no caber en el ancho de la ventana,
colapsa en una sola columna con scroll largo (el webview del sistema
suele abrirse por debajo de 1024 px). Cada tarjeta arrastra párrafos
explicativos y botones a todo el ancho.
```

**Proposed:**

```text
DES-005 §1 «Distribución de la página (CR-154)»: `GET /` sirve un
dashboard de dos zonas. Izquierda: tarjeta de vinculación con QR,
contador mm:ss, «Regenerar QR» y el URI copiable con «Copiar». Derecha:
tarjetas «Estado» (sesiones activas, vídeo, juegos compatibles como
fichas) y «Servidor» (autoarranque, mando virtual y detener), con una
fila por control: etiqueta y estado a la izquierda, acción compacta a la
derecha. Cabecera de una línea con el nombre y «Servidor activo».
El contenido es el de W2/W9/W10 sin cambios: mismas rutas, mismos
tokens, mismos ids y mismos textos contractuales (`<textarea readonly`,
«Sesiones activas: N», «Mando virtual (DualSense): Activado|Desactivado»,
botones «Activar/Desactivar mando virtual», `/stop`). Por debajo de
900 px la vinculación pasa arriba y las tarjetas de la derecha se
reparten el ancho; no se apilan cinco tarjetas en una columna.
```

## 3. Motivation

Petición del owner (2026-11-28): «el diseño es adecuado pero la distribución es confusa y antiintuitiva, simplificarla y compactarla, actualmente tiene todo en una sola columna y scroll quiero un dashboard simple y claro». La página se abre en el webview del sistema con ancho reducido, donde la rejilla de tres columnas colapsaba a una sola y obligaba a bajar para llegar a los controles.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 | no | la vinculación y el contrato no cambian | none |
| SPEC-010 | no | W2/W4/W5/W9/W10 definen contenido y acciones, no la distribución; se cumplen igual | none |
| DES-005 | yes | nueva distribución de la página | update (0.6.0) |
| TEST-0135 | no | anclas de contenido intactas; sigue pasando | none |
| TEST-0204 | no | estado y botones del mando virtual intactos | none |
| TEST-0146/0147/0148 | no | rutas `/qr` y `/qr/rotate` sin cambios | none |
| Code | yes | `server/ui/index.html`, `server/ui/styles.css` (markup y hoja; `webui.rs` sin cambios) | ~200 líneas |
| Data / migrations | no | sin datos nuevos | none |
| Integrations / contracts | no | sin rutas ni tokens nuevos | none |

## 5. Options considered

1. **Dashboard de dos zonas con filas de control compactas** — mantiene el contenido contractual, reduce la altura y evita el scroll en el webview.
2. Pestañas (Vinculación / Estado / Control) — oculta datos que la página debe mostrar a la vez (W2) y añade estado de navegación que nadie pide.
3. Dejar la rejilla de tres columnas y solo bajar los puntos de corte — seguía colapsando a una columna en el ancho real de la ventana.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la página gana jerarquía (vincular / estado / servidor) sin tocar el contrato: mismos ids, textos y acciones, así que los tests existentes siguen siendo válidos. La distribución nueva cabe sin scroll en una ventana de escritorio y degrada a dos zonas en vez de a cinco tarjetas apiladas.
- **Rollout:** misma release; solo presentación. Pendiente de revisión visual en el webview del escritorio.

## 7. Execution checklist

- [x] Target document(s) updated (DES-005 0.6.0)
- [x] Dependent documents updated (SPEC-010 sin cambios: el contenido se conserva)
- [x] Tests: sin TEST nuevo (presentación); TEST-0135 y TEST-0204 re-ejecutados en verde
- [x] `testing/traceability.md` rows updated (historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied (`server/ui`)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-28 | Buffy (agente) | Abierto y aplicado por petición del owner: dashboard compacto de dos zonas para la página local del Servidor PC |
| 0.2.0 | 2026-11-28 | Buffy (agente) | Tras revisión visual en Chromium headless: la ficha de juego se ajusta a su texto (`inline-flex` + `fit-content`, válido también en WebKitGTK), las tarjetas no se estiran para igualar alturas y las filas de control bajan el botón a su propia línea en vez de partir la etiqueta |
