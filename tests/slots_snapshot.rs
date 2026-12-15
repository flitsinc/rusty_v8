// Context slot tests that create a snapshot. A snapshot creator must not run
// while other threads create isolates (tests/test_api.rs keeps such tests
// sequential for the same reason), so these live in their own test binary,
// which Cargo runs as a separate process from tests/slots.rs.

use std::pin::pin;
use std::rc::Rc;

struct TestState;

#[test]
fn clear_all_context_slots() {
  v8::V8::set_flags_from_string("--expose_gc");
  v8::V8::initialize_platform(
    v8::new_unprotected_default_platform(0, false).make_shared(),
  );
  v8::V8::initialize();

  let mut snapshot_creator = v8::Isolate::snapshot_creator(None, None);

  {
    let scope = pin!(v8::HandleScope::new(&mut snapshot_creator));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);

    context.set_slot(Rc::new(TestState));
    context.clear_all_slots();
    assert!(context.get_slot::<TestState>().is_none());
    scope.set_default_context(context);
  }

  snapshot_creator
    .create_blob(v8::FunctionCodeHandling::Keep)
    .unwrap();
}
