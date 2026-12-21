//! Registro de tokens y sesiones del Servidor PC — SPEC-001 R2/R3/R6/R7,
//! DES-001 §5/§7. Owner único del almacén (ARCH §5): en esta iteración,
//! memoria del proceso (la persistencia cifrada es posterior).

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use crate::qr;
use twinpad_core::Token;
use twinpad_core::crypto;
use twinpad_core::handshake::TokenRecord;

/// Toma el lock del almacén; si el mutex está envenenado (pánico en otra
/// hebra), degrada a un almacén vacío: ninguna sesión previa sigue activa
/// y todo intento posterior recibe E3 (SPEC-001 §9) — seguro y sin `expect`.
fn lock_or_reset<'a>(
    mutex: &'a Mutex<HashMap<Token, IssuedToken>>,
) -> MutexGuard<'a, HashMap<Token, IssuedToken>> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Registro activo de un token emitido por el servidor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuedToken {
    pub record: TokenRecord,
    /// QR canónico asociado (para regeneración R7 y visualización).
    pub qr_uri: String,
}

/// Fuente de entropía y reloj inyectadas (DES-001 §11: `core` no hace I/O).
pub trait RandomBytes {
    fn fill(&self, buf: &mut [u8]);
}

/// Reloj del servidor en ms (R3: jamás el reloj del teléfono).
pub trait Clock {
    fn now_ms(&self) -> u64;
}

impl<T: Clock + ?Sized> Clock for &T {
    fn now_ms(&self) -> u64 {
        (**self).now_ms()
    }
}

/// Almacén en memoria de tokens emitidos. Un solo writer: el Servidor PC.
pub struct TokenStore<R: RandomBytes, C: Clock> {
    rng: R,
    clock: C,
    listen_addr: String,
    listen_port: u16,
    /// CR-144: dirección BT del adaptador cuando el canal SPP está publicado;
    /// `None` → el QR no lleva `b` y la app no ofrece el medio Bluetooth.
    bt_addr: Option<String>,
    inner: Mutex<HashMap<Token, IssuedToken>>,
}

impl<R: RandomBytes, C: Clock> TokenStore<R, C> {
    /// Almacén vacío; `listen_addr`/`listen_port` viajan dentro del QR (§4.1).
    pub fn new(rng: R, clock: C, listen_addr: String, listen_port: u16) -> Self {
        Self {
            rng,
            clock,
            listen_addr,
            listen_port,
            bt_addr: None,
            inner: Mutex::new(HashMap::new()),
        }
    }

    /// CR-144 (SPEC-012 R2): publica (o retira) la dirección BT del QR.
    pub fn with_bt_addr(mut self, bt_addr: Option<String>) -> Self {
        self.bt_addr = bt_addr;
        self
    }

    /// Genera un token nuevo con su QR (SPEC-001 §7 paso 1).
    pub fn issue(&self) -> IssuedToken {
        let mut bytes = [0u8; 32];
        self.rng.fill(&mut bytes);
        let token = Token(bytes);
        let issued = IssuedToken {
            record: TokenRecord {
                token,
                issued_at_ms: self.clock.now_ms(),
                consumed: false,
            },
            qr_uri: qr::format_uri(
                &self.listen_addr,
                self.listen_port,
                &token,
                self.bt_addr.as_deref(),
            ),
        };
        lock_or_reset(&self.inner).insert(token, issued.clone());
        issued
    }

    /// ROTACIÓN A DEMANDA del operador («Regenerar QR», CR-073 0.2.0):
    /// invalida el token no consumido y vigente (§8.3 — los reintentos con
    /// ese URI reciben E2/E3 por `lookup`) y emite uno nuevo DE INMEDIATO;
    /// sin QR vigente, simplemente emite. La rotación automática al
    /// vencer sigue siendo R7 (`ensure_fresh_qr`): solo el botón fuerza.
    pub fn rotate_qr(&self) -> (IssuedToken, u64) {
        let now = self.clock.now_ms();
        let stale_tokens: Vec<Token> = {
            let map = lock_or_reset(&self.inner);
            map.values()
                .filter(|t| !t.record.consumed && !crypto::is_expired(t.record.issued_at_ms, now))
                .map(|t| t.record.token)
                .collect()
        };
        for token in stale_tokens {
            lock_or_reset(&self.inner).remove(&token); // el vigente ya no se reutiliza
        }
        self.ensure_fresh_qr_with_ttl()
    }

    /// Igual que `ensure_fresh_qr`, pero también devuelve los ms restantes
    /// de validez del QR vigente (página local: contador y regeneración
    /// sin recargar, CR-073 W9). Sin QR vigente, el restante es el de un
    /// recién emitido: 0 < ms ≤ QR_VALIDITY_MS (R3: frontera exacta 300 s,
    /// saturación: reloj atrás no expira ni resta del total).
    pub fn ensure_fresh_qr_with_ttl(&self) -> (IssuedToken, u64) {
        let issued = self.ensure_fresh_qr();
        let now = self.clock.now_ms();
        let remaining_ms = issued
            .record
            .issued_at_ms
            .saturating_add(crypto::QR_VALIDITY_MS)
            .saturating_sub(now)
            .min(crypto::QR_VALIDITY_MS);
        (issued, remaining_ms)
    }

    /// R7: si el QR vigente expiró sin consumirse, lo reemplaza por uno
    /// nuevo automáticamente. Devuelve el QR vigente tras la operación.
    pub fn ensure_fresh_qr(&self) -> IssuedToken {
        let now = self.clock.now_ms();
        let expired_key = {
            let map = lock_or_reset(&self.inner);
            map.values()
                .find(|t| !t.record.consumed && crypto::is_expired(t.record.issued_at_ms, now))
                .map(|t| t.record.token)
        };
        if let Some(token) = expired_key {
            let mut map = lock_or_reset(&self.inner);
            map.remove(&token); // el token expirado no se reutiliza (R7)
        }
        match self.current_unconsumed(now) {
            Some(current) => current,
            None => self.issue(),
        }
    }

    /// El QR vigente: el único token no consumido y no expirado (invariante §14).
    fn current_unconsumed(&self, now: u64) -> Option<IssuedToken> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .values()
            .find(|t| !t.record.consumed && !crypto::is_expired(t.record.issued_at_ms, now))
            .cloned()
    }

    /// Busca el registro de un token presentado en `pair_request` (paso 6).
    pub fn lookup(&self, token: &Token) -> Option<TokenRecord> {
        lock_or_reset(&self.inner)
            .get(token)
            .map(|t| t.record.clone())
    }

    /// R2: marca el token como consumido (solo tras `Established`, §14).
    pub fn mark_consumed(&self, token: &Token) {
        if let Some(entry) = lock_or_reset(&self.inner).get_mut(token) {
            entry.record.consumed = true;
        }
    }

    /// §8.3: destruye la credencial; el reintento con esas credenciales es E3.
    pub fn revoke(&self, token: &Token) -> bool {
        lock_or_reset(&self.inner).remove(token).is_some()
    }
}

// ENG §6: unwrap permitido solo en tests.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    struct FixedRng(u8);
    impl RandomBytes for FixedRng {
        fn fill(&self, buf: &mut [u8]) {
            for b in buf.iter_mut() {
                *b = self.0;
            }
        }
    }

    /// RNG determinista que emite bytes distintos en cada llamada: útil para
    /// verificar que dos emisiones producen tokens diferentes (R7).
    struct IncrementingRng(std::cell::Cell<u8>);
    impl RandomBytes for IncrementingRng {
        fn fill(&self, buf: &mut [u8]) {
            let seed = self.0.get();
            for (i, b) in buf.iter_mut().enumerate() {
                *b = seed.wrapping_add(i as u8);
            }
            self.0.set(seed.wrapping_add(1));
        }
    }

    struct SteadyClock(u64);
    impl Clock for SteadyClock {
        fn now_ms(&self) -> u64 {
            self.0
        }
    }

    struct AdvancingClock(std::cell::Cell<u64>);
    impl Clock for AdvancingClock {
        fn now_ms(&self) -> u64 {
            self.0.get()
        }
    }

    fn store(clock: &impl Clock) -> TokenStore<FixedRng, &impl Clock> {
        TokenStore::new(FixedRng(7), clock, "192.168.1.50".into(), 8420)
    }

    // TEST-009 — verifies SPEC-001 (R7: regeneración automática del QR).
    #[test]
    fn expired_unconsumed_qr_is_replaced_automatically() {
        let clock = AdvancingClock(std::cell::Cell::new(1_000));
        let store = TokenStore::new(
            IncrementingRng(std::cell::Cell::new(1)),
            &clock,
            "192.168.1.50".into(),
            8420,
        );
        let first = store.ensure_fresh_qr();
        assert!(!first.record.consumed);

        // > 300 s después, `ensure_fresh_qr` reemplaza el QR sin intervención.
        clock.0.set(1_000 + 300_001);
        let second = store.ensure_fresh_qr();
        assert_ne!(second.record.token, first.record.token);
        assert_ne!(second.qr_uri, first.qr_uri);
        // El token expirado ya no está: si se presenta, responde E2 vía lookup.
        assert!(store.lookup(&first.record.token).is_none());
    }

    #[test]
    fn fresh_qr_within_300s_is_kept_not_regenerated() {
        let clock = AdvancingClock(std::cell::Cell::new(1_000));
        let store = store(&clock);
        let first = store.ensure_fresh_qr();
        clock.0.set(1_000 + 300_000); // frontera exacta: sigue vigente (R3)
        let second = store.ensure_fresh_qr();
        assert_eq!(second.record.token, first.record.token);
    }

    // TEST-005 — verifies SPEC-001 (R2: un solo uso; segundo intento → E3).
    #[test]
    fn consumed_token_is_not_served_again() {
        let store = store(&SteadyClock(1_000));
        let issued = store.issue();
        store.mark_consumed(&issued.record.token);
        let record = store.lookup(&issued.record.token).unwrap();
        assert!(record.consumed);
        // La máquina de `core` rechaza un registro consumido con E3.
        store.revoke(&issued.record.token);
        assert!(store.lookup(&issued.record.token).is_none());
    }

    // TEST-0323 (CR-219) — verifies SPEC-010 AC-9/W9: tras consumir el token
    // de una vinculación, `GET /qr` (ensure_fresh_qr) emite un token nuevo no
    // consumido y las consultas siguientes devuelven el mismo sin rotarlo.
    #[test]
    fn consumed_token_is_replaced_by_a_fresh_one_for_the_next_device() {
        let clock = SteadyClock(1_000);
        let store = TokenStore::new(
            IncrementingRng(std::cell::Cell::new(1)),
            &clock,
            "192.168.1.50".into(),
            8420,
        );
        let first = store.ensure_fresh_qr();
        store.mark_consumed(&first.record.token);

        let next = store.ensure_fresh_qr();
        assert_ne!(next.record.token, first.record.token);
        assert!(!next.record.consumed);
        // El token consumido sigue fuera de servicio (R2); el nuevo queda en el store.
        assert!(store.lookup(&first.record.token).unwrap().consumed);
        assert!(!store.lookup(&next.record.token).unwrap().consumed);
        // Las consultas repetidas de la página no rotan el token vigente.
        let again = store.ensure_fresh_qr();
        assert_eq!(again.record.token, next.record.token);
    }

    // TEST-0148 (CR-073 0.2.0) — verifies SPEC-010 (W9 manual: «Regenerar
    // QR» rota el QR: invalida el token vigente no consumido y emite uno
    // nuevo de inmediato; el URI anterior queda fuera (E2/E3 via lookup).
    #[test]
    fn rotate_qr_invalidates_current_consuming_token_and_issues_new() {
        let clock = AdvancingClock(std::cell::Cell::new(1_000));
        let store = TokenStore::new(
            IncrementingRng(std::cell::Cell::new(5)),
            &clock,
            "192.168.1.50".into(),
            8420,
        );
        let current = store.ensure_fresh_qr();
        let (rotated, ttl) = store.rotate_qr();
        assert_ne!(rotated.record.token, current.record.token);
        assert_ne!(rotated.qr_uri, current.qr_uri);
        assert!(!rotated.record.consumed);
        // TTL del nuevo token: 0 < ttl ≤ QR_VALIDITY_MS (recién emitido).
        assert!(ttl > 0 && ttl <= twinpad_core::crypto::QR_VALIDITY_MS);
        // El QR anterior ya no sirve: lookup sin registro → E3 en el wire.
        assert!(store.lookup(&current.record.token).is_none());
        // Sin QR vigente, rotar también emite (idempotencia operativa).
        let (again, _) = store.rotate_qr();
        assert_ne!(again.record.token, rotated.record.token);
    }

    #[test]
    fn issue_uses_server_clock_and_canonical_uri() {
        let store = store(&SteadyClock(42_000));
        let issued = store.issue();
        assert_eq!(issued.record.issued_at_ms, 42_000);
        let parsed = twinpad_core::qr::parse(&issued.qr_uri).unwrap();
        assert_eq!(parsed.server_port, 8420);
        assert_eq!(
            parsed.token,
            twinpad_core::message::b64_32(&issued.record.token.0)
        );
    }
}
