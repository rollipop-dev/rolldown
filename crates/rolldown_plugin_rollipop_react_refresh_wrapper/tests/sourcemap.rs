use std::{
  future::Future,
  pin::pin,
  sync::Arc,
  task::{Context, Poll, RawWaker, RawWakerVTable, Waker},
};

use arcstr::ArcStr;
use rolldown_common::{
  ImportAttributes, ModuleIdx, ModuleType, RUNTIME_MODULE_KEY, SourcemapChainElement,
};
use rolldown_plugin::{
  HookTransformArgs, HookTransformOutputMap, Plugin, PluginContext, TransformPluginContext,
};
use rolldown_plugin_rollipop_react_refresh_wrapper::{
  RollipopReactRefreshWrapperPlugin, RollipopReactRefreshWrapperPluginOptions,
};
use rolldown_utils::{pattern_filter::StringOrRegex, unique_arc::UniqueArc};

fn block_on<F: Future>(future: F) -> F::Output {
  fn noop_raw_waker() -> RawWaker {
    fn clone(_: *const ()) -> RawWaker {
      noop_raw_waker()
    }
    fn wake(_: *const ()) {}
    fn wake_by_ref(_: *const ()) {}
    fn drop(_: *const ()) {}

    RawWaker::new(std::ptr::null(), &RawWakerVTable::new(clone, wake, wake_by_ref, drop))
  }

  // SAFETY: The raw waker never dereferences the data pointer and is only used
  // to poll plugin futures that complete synchronously in this test.
  let waker = unsafe { Waker::from_raw(noop_raw_waker()) };
  let mut cx = Context::from_waker(&waker);
  let mut future = pin!(future);

  loop {
    match future.as_mut().poll(&mut cx) {
      Poll::Ready(output) => return output,
      Poll::Pending => std::thread::yield_now(),
    }
  }
}

#[test]
fn adds_refresh_wrapper_without_transforming_jsx_or_returning_map() {
  let input = ArcStr::from(
    "\
import { View } from 'react-native';

function HomeScreen() {
  const navigation = useNavigation();
  throw new Error('ROLLIPOP_SYMBOLICATE_RUNTIME_CHECK');
  return <View navigation={navigation} />;
}

export default HomeScreen;
",
  );
  let id = "/fixture/App.tsx";
  let plugin = RollipopReactRefreshWrapperPlugin::new(RollipopReactRefreshWrapperPluginOptions {
    cwd: "/fixture".to_string(),
    include: vec![StringOrRegex::String("**/*.tsx".to_string())],
    exclude: vec![],
    jsx_import_source: None,
    id: Some("host_app".to_string()),
  });
  let sourcemap_chain = UniqueArc::<Vec<SourcemapChainElement>>::new(vec![]);
  let ctx = Arc::new(TransformPluginContext::new(
    PluginContext::new_napi_context(),
    sourcemap_chain.weak_ref(),
    input.clone(),
    ArcStr::from(id),
    ModuleIdx::new(0),
    false,
  ));
  let module_type = ModuleType::Tsx;
  let attributes = ImportAttributes::default();
  let args = HookTransformArgs {
    id,
    raw_id: id,
    attributes: &attributes,
    code: &input,
    module_type: &module_type,
  };

  let output = block_on(plugin.transform(ctx, &args)).unwrap().expect("plugin should transform");
  let code = output.code.expect("plugin should return code");
  assert!(code.contains("function $RefreshReg$(type, id)"));
  assert!(code.contains("\"host_app\" + ' ' + \"/fixture/App.tsx\" + ' ' + id"));
  assert!(code.contains("import.meta.hot.accept"));
  assert!(code.contains("return <View navigation={navigation} />;"));
  assert!(!code.contains("jsx-dev-runtime"));
  assert!(matches!(output.map, HookTransformOutputMap::Null));
}

#[test]
fn adds_refresh_wrapper_to_js_file_when_module_type_is_jsx() {
  let input = ArcStr::from(
    "\
// @flow
import { View } from 'react-native';

function HomeScreen(props) {
  return <View title={props.title} />;
}

export default HomeScreen;
",
  );
  let id = "/fixture/FlowComponent.js";
  let plugin = RollipopReactRefreshWrapperPlugin::new(RollipopReactRefreshWrapperPluginOptions {
    cwd: "/fixture".to_string(),
    include: vec![StringOrRegex::String("**/*.js".to_string())],
    exclude: vec![],
    jsx_import_source: None,
    id: None,
  });
  let sourcemap_chain = UniqueArc::<Vec<SourcemapChainElement>>::new(vec![]);
  let ctx = Arc::new(TransformPluginContext::new(
    PluginContext::new_napi_context(),
    sourcemap_chain.weak_ref(),
    input.clone(),
    ArcStr::from(id),
    ModuleIdx::new(0),
    false,
  ));
  let module_type = ModuleType::Jsx;
  let attributes = ImportAttributes::default();
  let args = HookTransformArgs {
    id,
    raw_id: id,
    attributes: &attributes,
    code: &input,
    module_type: &module_type,
  };

  let output = block_on(plugin.transform(ctx, &args)).unwrap().expect("plugin should transform");
  let code = output.code.expect("plugin should return code");
  assert!(code.contains("function $RefreshReg$(type, id)"));
  assert!(code.contains("import.meta.hot.accept"));
  assert!(matches!(output.map, HookTransformOutputMap::Null));
}

#[test]
fn adds_refresh_wrapper_to_js_with_refresh_content() {
  let input = ArcStr::from(
    "\
function HomeScreen() {
  return React.createElement(View);
}
var _c;
$RefreshReg$(_c, 'HomeScreen');
",
  );
  let id = "/fixture/App.js";
  let plugin = RollipopReactRefreshWrapperPlugin::new(RollipopReactRefreshWrapperPluginOptions {
    cwd: "/fixture".to_string(),
    include: vec![StringOrRegex::String("**/*.js".to_string())],
    exclude: vec![],
    jsx_import_source: None,
    id: None,
  });
  let sourcemap_chain = UniqueArc::<Vec<SourcemapChainElement>>::new(vec![]);
  let ctx = Arc::new(TransformPluginContext::new(
    PluginContext::new_napi_context(),
    sourcemap_chain.weak_ref(),
    input.clone(),
    ArcStr::from(id),
    ModuleIdx::new(0),
    false,
  ));
  let module_type = ModuleType::Js;
  let attributes = ImportAttributes::default();
  let args = HookTransformArgs {
    id,
    raw_id: id,
    attributes: &attributes,
    code: &input,
    module_type: &module_type,
  };

  let output = block_on(plugin.transform(ctx, &args)).unwrap().expect("plugin should transform");
  let code = output.code.expect("plugin should return code");
  assert!(code.contains("function $RefreshReg$(type, id)"));
  assert!(code.contains("import.meta.hot.accept"));
  assert!(matches!(output.map, HookTransformOutputMap::Null));
}

#[test]
fn adds_refresh_wrapper_to_js_refresh_candidate_without_markers() {
  let input = ArcStr::from(
    "\
function HomeScreen() {
  return React.createElement(View);
}

export default HomeScreen;
",
  );
  let id = "/fixture/App.js";
  let plugin = RollipopReactRefreshWrapperPlugin::new(RollipopReactRefreshWrapperPluginOptions {
    cwd: "/fixture".to_string(),
    include: vec![StringOrRegex::String("**/*.js".to_string())],
    exclude: vec![],
    jsx_import_source: None,
    id: None,
  });
  let sourcemap_chain = UniqueArc::<Vec<SourcemapChainElement>>::new(vec![]);
  let ctx = Arc::new(TransformPluginContext::new(
    PluginContext::new_napi_context(),
    sourcemap_chain.weak_ref(),
    input.clone(),
    ArcStr::from(id),
    ModuleIdx::new(0),
    false,
  ));
  let module_type = ModuleType::Js;
  let attributes = ImportAttributes::default();
  let args = HookTransformArgs {
    id,
    raw_id: id,
    attributes: &attributes,
    code: &input,
    module_type: &module_type,
  };

  let output = block_on(plugin.transform(ctx, &args)).unwrap().expect("plugin should transform");
  let code = output.code.expect("plugin should return code");
  assert!(code.contains("function $RefreshReg$(type, id)"));
  assert!(code.contains("import.meta.hot.accept"));
  assert!(code.contains("import.meta.hot.invalidate"));
  assert!(matches!(output.map, HookTransformOutputMap::Null));
}

#[test]
fn adds_refresh_wrapper_when_clean_url_matches_include() {
  let input = ArcStr::from(
    "\
export const value = 1;
",
  );
  let id = "/fixture/App.js?raw";
  let plugin = RollipopReactRefreshWrapperPlugin::new(RollipopReactRefreshWrapperPluginOptions {
    cwd: "/fixture".to_string(),
    include: vec![StringOrRegex::String("**/*.js".to_string())],
    exclude: vec![],
    jsx_import_source: None,
    id: None,
  });
  let sourcemap_chain = UniqueArc::<Vec<SourcemapChainElement>>::new(vec![]);
  let ctx = Arc::new(TransformPluginContext::new(
    PluginContext::new_napi_context(),
    sourcemap_chain.weak_ref(),
    input.clone(),
    ArcStr::from(id),
    ModuleIdx::new(0),
    false,
  ));
  let module_type = ModuleType::Js;
  let attributes = ImportAttributes::default();
  let args = HookTransformArgs {
    id,
    raw_id: id,
    attributes: &attributes,
    code: &input,
    module_type: &module_type,
  };

  let output = block_on(plugin.transform(ctx, &args)).unwrap().expect("plugin should transform");
  let code = output.code.expect("plugin should return code");
  assert!(code.contains("function $RefreshReg$(type, id)"));
  assert!(code.contains("import.meta.hot.accept"));
  assert!(code.contains("import.meta.hot.invalidate"));
  assert!(matches!(output.map, HookTransformOutputMap::Null));
}

#[test]
fn adds_refresh_boundary_to_js_react_class_without_refresh_helpers() {
  let input = ArcStr::from(
    "\
class HomeScreen extends React.Component {
  render() {
    return React.createElement(View);
  }
}
",
  );
  let id = "/fixture/App.js";
  let plugin = RollipopReactRefreshWrapperPlugin::new(RollipopReactRefreshWrapperPluginOptions {
    cwd: "/fixture".to_string(),
    include: vec![StringOrRegex::String("**/*.js".to_string())],
    exclude: vec![],
    jsx_import_source: None,
    id: None,
  });
  let sourcemap_chain = UniqueArc::<Vec<SourcemapChainElement>>::new(vec![]);
  let ctx = Arc::new(TransformPluginContext::new(
    PluginContext::new_napi_context(),
    sourcemap_chain.weak_ref(),
    input.clone(),
    ArcStr::from(id),
    ModuleIdx::new(0),
    false,
  ));
  let module_type = ModuleType::Js;
  let attributes = ImportAttributes::default();
  let args = HookTransformArgs {
    id,
    raw_id: id,
    attributes: &attributes,
    code: &input,
    module_type: &module_type,
  };

  let output = block_on(plugin.transform(ctx, &args)).unwrap().expect("plugin should transform");
  let code = output.code.expect("plugin should return code");
  assert!(code.contains("import.meta.hot.accept"));
  assert!(code.contains("function $RefreshReg$(type, id)"));
  assert!(code.contains("import.meta.hot.invalidate"));
  assert!(matches!(output.map, HookTransformOutputMap::Null));
}

#[test]
fn skips_modules_excluded_by_filter() {
  let input = ArcStr::from("export const runtime = true;\n");
  let id = "/fixture/runtime.js";
  let plugin = RollipopReactRefreshWrapperPlugin::new(RollipopReactRefreshWrapperPluginOptions {
    cwd: "/fixture".to_string(),
    include: vec![StringOrRegex::String("**/*.js".to_string())],
    exclude: vec![StringOrRegex::String("**/runtime.js".to_string())],
    jsx_import_source: None,
    id: None,
  });
  let sourcemap_chain = UniqueArc::<Vec<SourcemapChainElement>>::new(vec![]);
  let ctx = Arc::new(TransformPluginContext::new(
    PluginContext::new_napi_context(),
    sourcemap_chain.weak_ref(),
    input.clone(),
    ArcStr::from(id),
    ModuleIdx::new(0),
    false,
  ));
  let module_type = ModuleType::Js;
  let attributes = ImportAttributes::default();
  let args = HookTransformArgs {
    id,
    raw_id: id,
    attributes: &attributes,
    code: &input,
    module_type: &module_type,
  };

  let output = block_on(plugin.transform(ctx, &args)).unwrap();
  assert!(output.is_none());
}

#[test]
fn skips_internal_runtime_module_even_when_included() {
  for id in [RUNTIME_MODULE_KEY.to_string(), format!("{RUNTIME_MODULE_KEY}?dev")] {
    let input = ArcStr::from("export const runtime = true;\n");
    let plugin = RollipopReactRefreshWrapperPlugin::new(RollipopReactRefreshWrapperPluginOptions {
      cwd: "/fixture".to_string(),
      include: vec![StringOrRegex::String("**/*.js".to_string())],
      exclude: vec![],
      jsx_import_source: None,
      id: None,
    });
    let sourcemap_chain = UniqueArc::<Vec<SourcemapChainElement>>::new(vec![]);
    let ctx = Arc::new(TransformPluginContext::new(
      PluginContext::new_napi_context(),
      sourcemap_chain.weak_ref(),
      input.clone(),
      ArcStr::from(id.as_str()),
      ModuleIdx::new(0),
      false,
    ));
    let module_type = ModuleType::Js;
    let attributes = ImportAttributes::default();
    let args = HookTransformArgs {
      id: id.as_str(),
      raw_id: id.as_str(),
      attributes: &attributes,
      code: &input,
      module_type: &module_type,
    };

    let output = block_on(plugin.transform(ctx, &args)).unwrap();
    assert!(output.is_none());
  }
}
