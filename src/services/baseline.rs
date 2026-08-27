//! Motor genérico de detección de cambios contra baseline.
//!
//! Generaliza el patrón que estrenó el tab Autostart: cada "superficie
//! vigilada" (servicios, tareas, hosts, claves de registro…) aporta una lista
//! de [`WatchedItem`], y este motor la compara contra una foto de referencia
//! ("estado bueno conocido") guardada en SQLite, clasificando cada ítem como
//! NUEVA / MODIFICADA / ELIMINADA. La primera foto se siembra en silencio; los
//! cambios son pegajosos hasta que el usuario acepta la baseline.

use crate::models::{AnomalyEvent, IncidentEvidence, PersistenceChange, RiskLevel, WatchedItem};
use crate::services::persistence::PersistenceStore;
use chrono::{DateTime, Utc};
use std::collections::HashSet;

/// Descripción de una superficie vigilada para construir textos de eventos.
pub struct SurfaceSpec {
    /// Id corto: se usa como `kind` de anomalía (`<id>-change`) y clave de tabla.
    pub id: &'static str,
    /// Título del evento cuando aparece un ítem nuevo.
    pub title_added: &'static str,
    /// Título del evento cuando un ítem cambia de valor.
    pub title_modified: &'static str,
    /// Título del evento cuando un ítem desaparece.
    pub title_removed: &'static str,
    /// Sustantivo con artículo para el resumen: "El servicio", "La tarea".
    pub summary_noun: &'static str,
}

/// Resultado de comparar una superficie contra su baseline.
///
/// Existe para distinguir dos situaciones que antes colapsaban en el mismo
/// `false` y eran indistinguibles para el llamador: "es la primera foto" (sano y
/// esperado) y "no se pudo leer la baseline" (la detección se quedó ciega).
///
/// Confundirlas es el peor modo de fallo posible en un producto cuyo argumento
/// central es detectar cambios: no avisa de menos, **parece funcionar**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffOutcome {
    /// No había baseline previa: se sembró en silencio con el estado actual.
    /// Es el comportamiento correcto en la primera ejecución.
    Seeded,
    /// Se comparó contra una baseline existente. Los ítems quedan anotados.
    Compared,
    /// No se pudo leer la baseline (almacenamiento inaccesible o corrupto).
    /// **No se sembró nada** y no hay detección de cambios en este ciclo.
    Unavailable,
}

impl DiffOutcome {
    /// `true` solo si hubo comparación real contra una baseline previa.
    pub fn compared(self) -> bool {
        matches!(self, Self::Compared)
    }

    /// `true` si el diff no pudo realizarse por un fallo de almacenamiento.
    /// El llamador debe hacerlo visible al usuario, no ignorarlo.
    pub fn is_unavailable(self) -> bool {
        matches!(self, Self::Unavailable)
    }
}

/// Compara `items` contra la baseline de la superficie y los anota con su
/// estado de cambio. Si la baseline está vacía (primera vez), la siembra con el
/// estado actual y no marca nada. Añade ítems sintéticos para los eliminados.
///
/// Ver [`DiffOutcome`] para la diferencia —importante— entre "primera foto" y
/// "no se pudo leer la baseline".
pub fn diff_surface(
    store: &PersistenceStore,
    surface_id: &str,
    items: &mut Vec<WatchedItem>,
) -> DiffOutcome {
    let baseline = match store.load_baseline(surface_id) {
        Ok(baseline) => baseline,
        Err(_) => return DiffOutcome::Unavailable,
    };

    if baseline.is_empty() {
        // Primera foto: aceptar todo como baseline "buena conocida".
        let _ = store.replace_baseline(surface_id, items);
        return DiffOutcome::Seeded;
    }

    let mut current_keys = HashSet::new();
    for item in items.iter_mut() {
        current_keys.insert(item.key.clone());
        item.change_status = match baseline.get(&item.key) {
            None => PersistenceChange::Added,
            Some(base) if base.value != item.value => PersistenceChange::Modified,
            Some(_) => PersistenceChange::Unchanged,
        };
    }

    // Ítems que estaban en la baseline y ya no aparecen: sintéticos eliminados.
    for (key, base) in &baseline {
        if !current_keys.contains(key) {
            let mut removed = base.clone();
            removed.change_status = PersistenceChange::Removed;
            items.push(removed);
        }
    }

    DiffOutcome::Compared
}

/// Construye un evento de anomalía para un ítem cambiado. A diferencia de las
/// heurísticas, no depende de "sospecha": cualquier cambio se reporta para dar
/// control explícito al usuario. Devuelve `None` para ítems sin cambios.
pub fn surface_change_event(
    detected_at: DateTime<Utc>,
    spec: &SurfaceSpec,
    item: &WatchedItem,
) -> Option<AnomalyEvent> {
    let (severity, score, title, verb) = match item.change_status {
        PersistenceChange::Added => (RiskLevel::High, 72_u16, spec.title_added, "apareció"),
        PersistenceChange::Modified => (RiskLevel::High, 68, spec.title_modified, "cambió"),
        PersistenceChange::Removed => (RiskLevel::Medium, 45, spec.title_removed, "desapareció"),
        PersistenceChange::Unchanged => return None,
    };

    Some(AnomalyEvent {
        event_id: format!(
            "anom-{}-{}chg-{}",
            detected_at.timestamp_millis(),
            spec.id,
            item.key
        ),
        detected_at,
        severity,
        score,
        status: "open".to_owned(),
        kind: format!("{}-change", spec.id),
        title: title.to_owned(),
        process_name: None,
        pid: None,
        parent_pid: None,
        parent_name: None,
        user: None,
        exe_path: Some(item.detail.clone()),
        sha256: None,
        cpu_percent: None,
        memory_mb: None,
        io_write_mb_delta: None,
        unique_public_remotes: None,
        unique_private_remotes: None,
        summary: format!(
            "{} '{}' {} respecto a la baseline conocida.",
            spec.summary_noun, item.label, verb
        ),
        root_cause_hypothesis:
            "cambio en una superficie vigilada respecto al estado bueno conocido".to_owned(),
        recommended_action:
            "Verificar el origen del cambio y aceptar la baseline solo si es legítimo.".to_owned(),
        evidence: vec![
            IncidentEvidence {
                kind: "item".to_owned(),
                label: "Elemento".to_owned(),
                value: item.label.clone(),
            },
            IncidentEvidence {
                kind: "detail".to_owned(),
                label: "Detalle".to_owned(),
                value: item.detail.clone(),
            },
            IncidentEvidence {
                kind: "change".to_owned(),
                label: "Cambio".to_owned(),
                value: item.change_status.label().to_owned(),
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &str, value: &str) -> WatchedItem {
        WatchedItem {
            key: key.to_owned(),
            value: value.to_owned(),
            label: key.to_owned(),
            detail: String::new(),
            ..Default::default()
        }
    }

    const SPEC: SurfaceSpec = SurfaceSpec {
        id: "test",
        title_added: "Nuevo",
        title_modified: "Modificado",
        title_removed: "Eliminado",
        summary_noun: "El elemento",
    };

    #[test]
    fn seeded_y_unavailable_no_se_confunden_con_compared() {
        // Es la distinción que evita que un fallo de almacenamiento deje la
        // detección ciega sin que nada lo indique.
        assert!(DiffOutcome::Compared.compared());
        assert!(!DiffOutcome::Seeded.compared());
        assert!(!DiffOutcome::Unavailable.compared());

        assert!(DiffOutcome::Unavailable.is_unavailable());
        assert!(!DiffOutcome::Seeded.is_unavailable());
        assert!(!DiffOutcome::Compared.is_unavailable());
    }

    #[test]
    fn item_sin_cambio_no_genera_evento() {
        let sin_cambio = item("svc", r"auto|C:\a.exe");
        assert!(surface_change_event(Utc::now(), &SPEC, &sin_cambio).is_none());
    }

    #[test]
    fn severidad_por_tipo_de_cambio() {
        let now = Utc::now();

        let mut nuevo = item("svc", "auto");
        nuevo.change_status = PersistenceChange::Added;
        let ev = surface_change_event(now, &SPEC, &nuevo).expect("alta genera evento");
        assert_eq!(ev.kind, "test-change");
        assert_eq!(ev.severity, RiskLevel::High);

        let mut modificado = item("svc", "manual");
        modificado.change_status = PersistenceChange::Modified;
        let ev = surface_change_event(now, &SPEC, &modificado).expect("cambio genera evento");
        assert_eq!(ev.severity, RiskLevel::High);

        // Que algo desaparezca suele ser una desinstalación legítima: menos grave
        // que una aparición o una modificación.
        let mut eliminado = item("svc", "auto");
        eliminado.change_status = PersistenceChange::Removed;
        let ev = surface_change_event(now, &SPEC, &eliminado).expect("baja genera evento");
        assert_eq!(ev.severity, RiskLevel::Medium);
        assert!(ev.score < 60);
    }

    #[test]
    fn evento_lleva_evidencia_del_cambio() {
        let mut nuevo = item("svc", "auto");
        nuevo.change_status = PersistenceChange::Added;
        let ev = surface_change_event(Utc::now(), &SPEC, &nuevo).expect("evento");
        let cambio = ev
            .evidence
            .iter()
            .find(|e| e.kind == "change")
            .expect("la evidencia incluye el tipo de cambio");
        assert_eq!(cambio.value, "NUEVA");
    }
}
