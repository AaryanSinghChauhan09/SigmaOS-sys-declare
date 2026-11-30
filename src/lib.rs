//! SigmaOS Sys-Declare
//!
//! Declarative system configuration with diff-and-apply semantics.
//! Callers describe a desired `SystemSpec`; the engine diffs against current
//! state and produces a `DiffPlan` listing only the changes required.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// A single component's desired state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentSpec {
    pub name: String,
    pub version: String,
    pub enabled: bool,
    pub params: BTreeMap<String, String>,
}

/// The full desired system state.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SystemSpec {
    components: BTreeMap<String, ComponentSpec>,
}

impl SystemSpec {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, spec: ComponentSpec) {
        self.components.insert(spec.name.clone(), spec);
    }

    pub fn get(&self, name: &str) -> Option<&ComponentSpec> {
        self.components.get(name)
    }

    pub fn component_names(&self) -> BTreeSet<&str> {
        self.components.keys().map(|s| s.as_str()).collect()
    }
}

/// An atomic change that must be applied to reach the desired state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    /// Install a component that is absent from current state.
    Install(ComponentSpec),
    /// Remove a component that is absent from desired state.
    Remove(String),
    /// Update a component whose version or params differ.
    Update {
        name: String,
        desired: ComponentSpec,
    },
    /// Enable or disable a component.
    SetEnabled { name: String, enabled: bool },
}

/// An ordered list of changes to apply.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct DiffPlan {
    pub changes: Vec<Change>,
}

impl DiffPlan {
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    pub fn len(&self) -> usize {
        self.changes.len()
    }
}

#[derive(Debug, Error)]
pub enum DeclareError {
    #[error("component name is empty")]
    EmptyName,
    #[error("component '{0}' has an empty version")]
    EmptyVersion(String),
}

/// Validate a `ComponentSpec`.
pub fn validate_spec(spec: &ComponentSpec) -> Result<(), DeclareError> {
    if spec.name.is_empty() {
        return Err(DeclareError::EmptyName);
    }
    if spec.version.is_empty() {
        return Err(DeclareError::EmptyVersion(spec.name.clone()));
    }
    Ok(())
}

/// Compute the diff between `current` and `desired` system specs.
pub fn diff(current: &SystemSpec, desired: &SystemSpec) -> DiffPlan {
    let mut changes = Vec::new();

    // Components to remove (in current but not desired)
    for name in current.component_names() {
        if desired.get(name).is_none() {
            changes.push(Change::Remove(name.to_string()));
        }
    }

    // Components to install or update
    for name in desired.component_names() {
        match current.get(name) {
            None => {
                let spec = desired.get(name).unwrap().clone();
                changes.push(Change::Install(spec));
            }
            Some(cur) => {
                let des = desired.get(name).unwrap();
                if cur.version != des.version || cur.params != des.params {
                    changes.push(Change::Update {
                        name: name.to_string(),
                        desired: des.clone(),
                    });
                } else if cur.enabled != des.enabled {
                    changes.push(Change::SetEnabled {
                        name: name.to_string(),
                        enabled: des.enabled,
                    });
                }
            }
        }
    }

    changes.sort_by(|a, b| format!("{:?}", a).cmp(&format!("{:?}", b)));
    DiffPlan { changes }
}

/// Apply a `DiffPlan` to `current`, producing the resulting `SystemSpec`.
pub fn apply(current: &SystemSpec, plan: &DiffPlan) -> SystemSpec {
    let mut next = current.clone();
    for change in &plan.changes {
        match change {
            Change::Install(spec) => next.add(spec.clone()),
            Change::Remove(name) => {
                next.components.remove(name);
            }
            Change::Update { desired, .. } => next.add(desired.clone()),
            Change::SetEnabled { name, enabled } => {
                if let Some(c) = next.components.get_mut(name) {
                    c.enabled = *enabled;
                }
            }
        }
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comp(name: &str, version: &str, enabled: bool) -> ComponentSpec {
        ComponentSpec {
            name: name.to_string(),
            version: version.to_string(),
            enabled,
            params: BTreeMap::new(),
        }
    }

    // Arrange: identical current and desired
    // Act: diff()
    // Assert: no changes
    #[test]
    fn test_no_changes_when_specs_identical_aaa() {
        let mut sys = SystemSpec::new();
        sys.add(comp("sigma-pkg", "1.0.0", true));
        let plan = diff(&sys, &sys.clone());
        assert!(plan.is_empty());
    }

    // Arrange: current has component, desired does not
    // Act: diff()
    // Assert: one Remove change
    #[test]
    fn test_remove_component_not_in_desired_aaa() {
        let mut current = SystemSpec::new();
        current.add(comp("old-component", "1.0", true));
        let desired = SystemSpec::new();
        let plan = diff(&current, &desired);
        assert_eq!(plan.len(), 1);
        assert!(matches!(&plan.changes[0], Change::Remove(n) if n == "old-component"));
    }

    // Arrange: desired has new component, current does not
    // Act: diff()
    // Assert: one Install change
    #[test]
    fn test_install_new_component_aaa() {
        let current = SystemSpec::new();
        let mut desired = SystemSpec::new();
        desired.add(comp("sigma-firewall", "2.0.0", true));
        let plan = diff(&current, &desired);
        assert_eq!(plan.len(), 1);
        assert!(matches!(&plan.changes[0], Change::Install(s) if s.name == "sigma-firewall"));
    }

    // Arrange: same component, different version
    // Act: diff()
    // Assert: one Update change
    #[test]
    fn test_update_changed_version_aaa() {
        let mut current = SystemSpec::new();
        current.add(comp("sigma-rollback", "1.0.0", true));
        let mut desired = SystemSpec::new();
        desired.add(comp("sigma-rollback", "2.0.0", true));
        let plan = diff(&current, &desired);
        assert_eq!(plan.len(), 1);
        assert!(
            matches!(&plan.changes[0], Change::Update { name, .. } if name == "sigma-rollback")
        );
    }

    // Arrange: validate_spec with empty name
    // Act: validate_spec
    // Assert: EmptyName error
    #[test]
    fn test_validate_empty_name_rejected_aaa() {
        let spec = comp("", "1.0", true);
        assert!(matches!(validate_spec(&spec), Err(DeclareError::EmptyName)));
    }

    // Arrange: validate_spec with empty version
    // Act: validate_spec
    // Assert: EmptyVersion error
    #[test]
    fn test_validate_empty_version_rejected_aaa() {
        let spec = comp("sigma-pkg", "", true);
        assert!(matches!(
            validate_spec(&spec),
            Err(DeclareError::EmptyVersion(_))
        ));
    }

    // Arrange: current has old/extra components, desired has updated/new ones
    // Act: plan = diff(&current, &desired); next = apply(&current, &plan)
    // Assert: diff(&next, &desired) is empty (idempotent convergence)
    #[test]
    fn test_apply_reaches_idempotent_desired_state_aaa() {
        let mut current = SystemSpec::new();
        current.add(comp("sigma-kernel", "6.10.0", true));
        current.add(comp("legacy-svc", "1.0.0", true));

        let mut desired = SystemSpec::new();
        desired.add(comp("sigma-kernel", "6.11.0", true));
        desired.add(comp("sigma-pf", "0.1.0", true));

        let plan = diff(&current, &desired);
        let next = apply(&current, &plan);
        assert!(diff(&next, &desired).is_empty());
        assert!(next.get("legacy-svc").is_none());
        assert_eq!(
            next.get("sigma-pf").map(|s| s.version.as_str()),
            Some("0.1.0")
        );
    }

    // Arrange: component enabled state toggled
    // Act: apply SetEnabled plan
    // Assert: enabled flag updated without altering version
    #[test]
    fn test_apply_set_enabled_aaa() {
        let mut current = SystemSpec::new();
        current.add(comp("sigma-audit", "0.1.0", false));
        let mut desired = SystemSpec::new();
        desired.add(comp("sigma-audit", "0.1.0", true));

        let plan = diff(&current, &desired);
        let next = apply(&current, &plan);
        assert_eq!(next.get("sigma-audit").map(|s| s.enabled), Some(true));
        assert!(diff(&next, &desired).is_empty());
    }
}
