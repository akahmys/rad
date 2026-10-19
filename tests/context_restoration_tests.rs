use rad::config::{ExecutionConfig, PermissionConfig};
use rad::dag::Dag;
use rad::fs::FsSandbox;
use rad::ipc::RasRpcCommand;
use rad::process::ProcessManager;
use rad::wasm::WasmRuntime;

use parking_lot::Mutex;
use std::collections::HashMap;
use std::fs;
use std::sync::Arc;

struct TestContext {
    _sandbox: Arc<FsSandbox>,
    _process_manager: Arc<ProcessManager>,
    _active_processes: Arc<Mutex<HashMap<String, rad::process::RunningProcess>>>,
    runtime: WasmRuntime,
}

/// `root` is shared between the two sessions below, which is what makes the
/// restart real: the `dag` module persists to `<workspace>/.rad/sessions/` and
/// reloads from it, where the test used to simulate persistence by handing both
/// sessions the same in-memory `Arc`.
fn setup_test_context(perms: PermissionConfig, root: &std::path::Path) -> TestContext {
    let workspace = root.join("workspace");
    let snapshots = root.join("snapshots");
    fs::create_dir_all(&workspace).unwrap();
    fs::create_dir_all(&snapshots).unwrap();

    let sandbox = Arc::new(FsSandbox::new(
        workspace.clone(),
        snapshots,
        perms.fs_read_allow.clone(),
        perms.fs_write_allow.clone(),
    ));
    let process_manager = Arc::new(ProcessManager::new());
    let active_processes = Arc::new(Mutex::new(HashMap::new()));

    let wasm_path = "target/wasm32-wasip2/debug/rad_orchestrator.wasm";
    let dag_subsystem = Arc::new(rad::dag::DagSubsystemImpl {
        kernel: dag_kernel(&workspace),
    });
    let network_subsystem = Arc::new(rad::http::HttpManager);
    let (event_tx, _event_rx) = std::sync::mpsc::channel();
    let runtime = WasmRuntime::new(
        "test-extension".to_string(),
        std::path::Path::new(wasm_path),
        "orchestrator".to_string(),
        perms,
        sandbox.clone() as Arc<dyn rad::subsystems::FsSubsystem>,
        process_manager.clone() as Arc<dyn rad::subsystems::ProcessSubsystem>,
        dag_subsystem,
        network_subsystem,
        active_processes.clone(),
        event_tx,
        None,
        false,
        15000,
    )
    .unwrap();

    TestContext {
        _sandbox: sandbox,
        _process_manager: process_manager,
        _active_processes: active_processes,
        runtime,
    }
}

fn call_rpc(ctx: &mut TestContext, command: RasRpcCommand) -> Result<serde_json::Value, String> {
    use rad::wasm::bindings::RadExtensionImports;
    let wit_cmd = rad::wasm::bindings::wit::RasRpcCommand::from(command);
    let res = ctx.runtime.store.data_mut().host_rpc(wit_cmd);
    match res {
        Ok(json_str) => {
            if json_str.is_empty() || json_str == "null" {
                Ok(serde_json::Value::Null)
            } else {
                serde_json::from_str(&json_str).map_err(|e| e.to_string())
            }
        }
        Err(err_msg) => Err(err_msg),
    }
}

#[test]
fn test_context_restoration() {
    let perms = PermissionConfig {
        fs_read_allow: vec!["*".to_string()],
        fs_write_allow: vec!["*".to_string()],
        execution: Some(ExecutionConfig {
            allow_bash: true,
            allow_commands: vec![],
            block_commands: vec![],
        }),
        ..Default::default()
    };

    // Shared workspace: the module's session file is what carries the
    // conversation from one session to the next. There is no in-memory `Dag`
    // to pass along any more — that was how this test used to fake the restart.
    let root = tempfile::tempdir().unwrap();

    // 1. First runtime session
    {
        let mut ctx = setup_test_context(perms.clone(), root.path());

        // Create some nodes in the DAG
        let node_id_val = call_rpc(
            &mut ctx,
            RasRpcCommand::CreateNode {
                parent_id: "".to_string(),
                node_type: "user".to_string(),
            },
        )
        .unwrap();
        let node_id = node_id_val.as_str().unwrap().to_string();

        call_rpc(
            &mut ctx,
            RasRpcCommand::SetNodeText {
                node_id: node_id.clone(),
                text: "Hello from previous session".to_string(),
            },
        )
        .unwrap();
    }

    // 2. Second runtime session (restored from the same DAG instance)
    {
        let mut ctx = setup_test_context(perms, root.path());

        // Get DAG via RPC in the new session and verify the node and its text still exist
        let dag_val = call_rpc(&mut ctx, RasRpcCommand::GetDag).unwrap();
        let restored_dag: Dag = serde_json::from_value(dag_val).unwrap();

        assert!(restored_dag.current_node_id.is_some());
        let current_node = restored_dag
            .nodes
            .get(restored_dag.current_node_id.as_ref().unwrap())
            .unwrap();
        assert_eq!(current_node.node_type, "user");
        assert_eq!(current_node.text, "Hello from previous session");
    }
}

/// A kernel holding `modules/dag`, in its own workspace.
///
/// The subsystem takes one from AWU 990 on: the module owns the conversation
/// and the host keeps no copy, so a test that drives `CreateNode` or `GetDag`
/// needs a real one. Its own workspace because the module writes its session
/// file relative to whatever the kernel preopens.
fn dag_kernel(workspace: &std::path::Path) -> std::sync::Arc<rad::kernel::KernelShared> {
    let shared = rad::kernel::KernelShared::with_workspace(workspace);
    let mut path = std::path::PathBuf::from("target/wasm32-wasip2/debug/dag_module.wasm");
    if !path.exists() {
        path = std::path::PathBuf::from("target/wasm32-wasip2/release/dag_module.wasm");
    }
    let rt = rad::kernel::ModuleRuntime::load(
        "dag",
        &path,
        &shared.engine,
        std::sync::Arc::downgrade(&shared),
    )
    .unwrap_or_else(|e| panic!("dag module should load: {e}"));
    shared
        .registry
        .lock()
        .register(rt.manifest.clone())
        .unwrap();
    shared
        .modules
        .lock()
        .insert("dag".to_string(), std::sync::Arc::new(Mutex::new(rt)));
    shared
        .call(
            "test",
            "dag",
            "dag.open",
            &serde_json::json!({ "session_id": "test" }).to_string(),
        )
        .expect("dag.open should succeed");
    shared
}
