pub use rad_models::{Dag, DagNode};

#[cfg(test)]
mod tests;

/// The host's door to the conversation, which `modules/dag` owns.
///
/// **There is no host-side copy, as of AWU 990.** There was one until then, kept
/// in step by refreshing it after every mutation, and it went wrong four times:
/// rollback, session reset and `/compact`'s merge each wrote it without telling
/// the module, and each failure surfaced a turn later somewhere unrelated. Two
/// graphs with nothing able to see them diverge is the thing this removes.
///
/// A `dag` module is therefore required, the same way stages 5 to 7 made theirs
/// required by deleting the extensions they replaced.
pub struct DagSubsystemImpl {
    pub kernel: std::sync::Arc<crate::kernel::KernelShared>,
}

impl DagSubsystemImpl {
    /// Runs one operation on the `dag` module.
    ///
    /// Routed by method rather than by module name, so a replacement registered
    /// under another name still answers (ARCHITECTURE-NEXT.md §3.6.8).
    fn on_module(
        &self,
        method: &str,
        payload: &serde_json::Value,
    ) -> Result<String, crate::error::UnifiedError> {
        if self.kernel.provider_of(method).is_none() {
            // Said in full because it reaches someone whose conversation just
            // stopped working: "not found" would send them looking at the graph
            // rather than at their configuration.
            return Err(crate::error::UnifiedError::l1(
                format!(
                    "no `dag` module provides '{method}'. Add one to `modules` \
                     in ~/.rad/config.json — the conversation lives there now."
                ),
                "Dag",
            ));
        }
        self.kernel
            .call("host", "dag", method, &payload.to_string())
            .map_err(|e| crate::error::UnifiedError::l1(e, "Dag"))
    }

    /// The reply as JSON.
    fn json(
        &self,
        method: &str,
        payload: &serde_json::Value,
    ) -> Result<serde_json::Value, crate::error::UnifiedError> {
        let reply = self.on_module(method, payload)?;
        serde_json::from_str(&reply)
            .map_err(|e| crate::error::UnifiedError::l1(e.to_string(), "Dag"))
    }

    /// A mutation that answers with the new node's id.
    fn id_of(
        &self,
        method: &str,
        payload: &serde_json::Value,
    ) -> Result<String, crate::error::UnifiedError> {
        let value = self.json(method, payload)?;
        value
            .get("id")
            .and_then(serde_json::Value::as_str)
            .map(ToString::to_string)
            .ok_or_else(|| {
                crate::error::UnifiedError::l1(format!("{method} returned no id"), "Dag")
            })
    }
}

impl crate::subsystems::DagSubsystem for DagSubsystemImpl {
    fn create_node(
        &self,
        parent_id: &str,
        node_type: &str,
    ) -> Result<String, crate::error::UnifiedError> {
        self.id_of(
            "dag.create_node",
            &serde_json::json!({ "parent_id": parent_id, "node_type": node_type }),
        )
    }

    fn set_node_text(&self, node_id: &str, text: &str) -> Result<(), crate::error::UnifiedError> {
        self.on_module(
            "dag.set_node_text",
            &serde_json::json!({ "node_id": node_id, "text": text }),
        )
        .map(|_| ())
    }

    fn merge_nodes(
        &self,
        node_ids: &[String],
        summary_text: &str,
    ) -> Result<String, crate::error::UnifiedError> {
        self.id_of(
            "dag.merge_nodes",
            &serde_json::json!({ "node_ids": node_ids, "summary_text": summary_text }),
        )
    }

    fn delete_node(&self, node_id: &str) -> Result<(), crate::error::UnifiedError> {
        self.on_module(
            "dag.delete_node",
            &serde_json::json!({ "node_id": node_id }),
        )
        .map(|_| ())
    }

    fn get_dag(&self) -> Result<serde_json::Value, crate::error::UnifiedError> {
        self.json("dag.get", &serde_json::json!({}))
    }
}
