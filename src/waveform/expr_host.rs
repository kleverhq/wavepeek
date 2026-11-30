use std::cell::{Cell, RefCell};
use std::collections::HashMap;
#[cfg(test)]
use std::path::Path;
use std::rc::Rc;

use crate::error::WavepeekError;
use crate::expr::{
    DiagnosticLayer, ExprDiagnostic, ExprType, ExpressionHost, SampledValue, SignalHandle, Span,
};
use crate::waveform::{ExprResolvedSignal, RawSignal, Waveform};

pub(crate) trait RuntimeExpressionHost: ExpressionHost {
    fn take_waveform_error(&self) -> Option<WavepeekError> {
        None
    }
}

#[derive(Debug)]
pub(crate) struct WaveformExprHost<'report> {
    waveform: Rc<RefCell<Waveform<'report>>>,
    scope: Option<String>,
    handles_by_name: RefCell<HashMap<String, SignalHandle>>,
    raw_handles: RefCell<HashMap<ondas::SignalSelector, SignalHandle>>,
    signals_by_handle: RefCell<HashMap<SignalHandle, Rc<ExprResolvedSignal>>>,
    next_handle: Cell<u32>,
    read_error: RefCell<Option<WavepeekError>>,
}

#[cfg(test)]
impl WaveformExprHost<'static> {
    pub(crate) fn open(path: &Path) -> Result<Self, WavepeekError> {
        let waveform = Rc::new(RefCell::new(Waveform::open(path)?));
        Ok(Self::from_shared(waveform))
    }

    pub(crate) fn new(waveform: Waveform<'static>) -> Self {
        Self::from_shared(Rc::new(RefCell::new(waveform)))
    }

    pub(crate) fn from_shared(waveform: Rc<RefCell<Waveform<'static>>>) -> Self {
        Self::from_shared_scoped(waveform, None)
    }
}

impl<'report> WaveformExprHost<'report> {
    pub(crate) fn from_shared_scoped(
        waveform: Rc<RefCell<Waveform<'report>>>,
        scope: Option<&str>,
    ) -> Self {
        Self {
            waveform,
            scope: scope.map(str::to_string),
            handles_by_name: RefCell::new(HashMap::new()),
            raw_handles: RefCell::new(HashMap::new()),
            signals_by_handle: RefCell::new(HashMap::new()),
            next_handle: Cell::new(1),
            read_error: RefCell::new(None),
        }
    }

    fn read_diagnostic(&self, error: WavepeekError, code: &'static str) -> ExprDiagnostic {
        let diagnostic = ExprDiagnostic {
            layer: DiagnosticLayer::Runtime,
            code,
            message: error.to_string(),
            primary_span: Span::new(0, 0),
            notes: vec![],
        };
        self.read_error.replace(Some(error));
        diagnostic
    }

    fn resolved_signal(
        &self,
        handle: SignalHandle,
    ) -> Result<Rc<ExprResolvedSignal>, ExprDiagnostic> {
        self.signals_by_handle
            .borrow()
            .get(&handle)
            .cloned()
            .ok_or_else(|| ExprDiagnostic {
                layer: DiagnosticLayer::Semantic,
                code: "HOST-UNKNOWN-SIGNAL",
                message: format!("unknown signal handle {}", handle.0),
                primary_span: Span::new(0, 0),
                notes: vec![],
            })
    }

    pub(crate) fn resolved_signal_for_handle(
        &self,
        handle: SignalHandle,
    ) -> Result<ExprResolvedSignal, WavepeekError> {
        Ok((*self
            .resolved_signal(handle)
            .map_err(|diagnostic| WavepeekError::Internal(diagnostic.message))?)
        .clone())
    }

    pub(crate) fn bind_raw_signal(&self, selected: &RawSignal) -> SignalHandle {
        *self
            .raw_handles
            .borrow_mut()
            .entry(selected.selector.clone())
            .or_insert_with(|| self.register_signal(selected.expression.clone()))
    }

    fn register_signal(&self, resolved: ExprResolvedSignal) -> SignalHandle {
        let handle = SignalHandle(self.next_handle.get());
        self.next_handle.set(handle.0 + 1);
        self.signals_by_handle
            .borrow_mut()
            .insert(handle, Rc::new(resolved));
        handle
    }
}

impl RuntimeExpressionHost for WaveformExprHost<'_> {
    fn take_waveform_error(&self) -> Option<WavepeekError> {
        self.read_error.take()
    }
}

impl ExpressionHost for WaveformExprHost<'_> {
    fn resolve_signal(&self, name: &str) -> Result<SignalHandle, ExprDiagnostic> {
        if let Some(handle) = self.handles_by_name.borrow().get(name).copied() {
            return Ok(handle);
        }

        let resolved = self
            .waveform
            .borrow()
            .resolve_expr_signal_with_diagnostic(name, self.scope.as_deref())
            .map_err(|error| ExprDiagnostic {
                layer: DiagnosticLayer::Semantic,
                code: if matches!(error, WavepeekError::SignalNotFound(_)) {
                    "HOST-UNKNOWN-SIGNAL"
                } else {
                    "HOST-SIGNAL-ERROR"
                },
                message: error.to_string(),
                primary_span: Span::new(0, 0),
                notes: vec![],
            })?;

        let handle = self.register_signal(resolved);
        self.handles_by_name
            .borrow_mut()
            .insert(name.to_string(), handle);
        Ok(handle)
    }

    fn signal_type(&self, handle: SignalHandle) -> Result<ExprType, ExprDiagnostic> {
        Ok(self.resolved_signal(handle)?.expr_type.clone())
    }

    fn sample_value(
        &self,
        handle: SignalHandle,
        timestamp: u64,
    ) -> Result<SampledValue, ExprDiagnostic> {
        let resolved = self.resolved_signal(handle)?;
        self.waveform
            .borrow_mut()
            .sample_expr_value(&resolved, timestamp)
            .map_err(|error| self.read_diagnostic(error, "HOST-SAMPLE-ERROR"))
    }

    fn event_occurred(&self, handle: SignalHandle, timestamp: u64) -> Result<bool, ExprDiagnostic> {
        let resolved = self.resolved_signal(handle)?;
        self.waveform
            .borrow_mut()
            .expr_event_occurred(&resolved, timestamp)
            .map_err(|error| self.read_diagnostic(error, "HOST-EVENT-ERROR"))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::rc::Rc;

    use tempfile::NamedTempFile;

    use super::WaveformExprHost;
    use crate::expr::{
        ExprValuePayload, ExpressionHost, SignalHandle, bind_logical_expr_ast,
        eval_logical_expr_at, parse_logical_expr_ast,
    };
    use crate::waveform::Waveform;

    const RICH_VCD: &str = concat!(
        "$date\n  today\n$end\n",
        "$version\n  wavepeek-expr-rich-types\n$end\n",
        "$timescale 1ns $end\n",
        "$scope module top $end\n",
        "$var wire 1 ! clk $end\n",
        "$var event 1 \" ev $end\n",
        "$scope module ev $end\n",
        "$var wire 1 & triggered $end\n",
        "$upscope $end\n",
        "$var real 1 # temp $end\n",
        "$var string 1 $ msg $end\n",
        "$var enum 2 % state $end\n",
        "$upscope $end\n",
        "$enddefinitions $end\n",
        "#0\n",
        "0!\n",
        "1&\n",
        "r0.5 #\n",
        "sidle $\n",
        "b00 %\n",
        "#10\n",
        "1!\n",
        "1\"\n",
        "0&\n",
        "r1.5 #\n",
        "sgo $\n",
        "b01 %\n",
        "#20\n",
        "0!\n",
        "1&\n",
        "r1.5 #\n",
        "shold $\n",
        "b10 %\n",
    );

    #[test]
    fn waveform_expr_host_distinguishes_triggered_signal_suffix_from_raw_event_call() {
        for filename in [
            "expr_triggered_collision.vcd",
            "expr_triggered_collision.fst",
        ] {
            let host =
                WaveformExprHost::open(&fixture_path(filename)).expect("fixture should open");
            let ast = parse_logical_expr_ast("!top.ev.triggered && top.ev.triggered()")
                .expect("expression should parse");
            let bound = bind_logical_expr_ast(&ast, &host).expect("expression should bind");
            let value =
                eval_logical_expr_at(&bound, &host, 10).expect("expression should evaluate");

            assert!(matches!(
                value.payload,
                ExprValuePayload::Integral { ref bits, .. } if bits == "1"
            ));
        }
    }

    #[test]
    fn waveform_expr_host_supports_recovered_bit_vector_cast_on_vcd_and_fst() {
        for filename in ["m2_core.vcd", "m2_core.fst"] {
            let host =
                WaveformExprHost::open(&fixture_path(filename)).expect("fixture should open");
            let ast =
                parse_logical_expr_ast("type(top.data)'(3)").expect("expression should parse");
            let bound = bind_logical_expr_ast(&ast, &host).expect("expression should bind");
            let value = eval_logical_expr_at(&bound, &host, 0).expect("expression should evaluate");
            assert!(matches!(
                value.payload,
                ExprValuePayload::Integral { ref bits, .. } if bits == "00000011"
            ));
        }
    }

    #[test]
    fn waveform_expr_host_reports_missing_enum_metadata_on_vcd() {
        let fixture = write_fixture(RICH_VCD, "rich-types.vcd");
        let host = WaveformExprHost::open(fixture.path()).expect("fixture should open");
        let ast = parse_logical_expr_ast("type(top.state)::BUSY").expect("expression should parse");
        let error = bind_logical_expr_ast(&ast, &host).expect_err("bind should fail");

        assert_eq!(error.code, "EXPR-SEMANTIC-METADATA");
    }

    #[test]
    fn waveform_expr_host_reuses_cached_handles_and_supports_shared_construction() {
        let fixture = write_fixture(RICH_VCD, "rich-types.vcd");
        let waveform = Waveform::open(fixture.path()).expect("fixture should open");
        let host = WaveformExprHost::new(waveform);
        let first = host
            .resolve_signal("top.clk")
            .expect("first lookup should resolve");
        let second = host
            .resolve_signal("top.clk")
            .expect("second lookup should resolve");
        assert_eq!(first, second);

        let shared = Rc::new(std::cell::RefCell::new(
            Waveform::open(fixture.path()).expect("shared waveform should open"),
        ));
        let shared_host = WaveformExprHost::from_shared(shared);
        let handle = shared_host
            .resolve_signal("top.ev")
            .expect("shared host should resolve event");
        assert_eq!(shared_host.signal_type(handle).expect("type").width, 0);
    }

    #[test]
    fn waveform_expr_host_unknown_handles_map_to_stable_errors() {
        let fixture = write_fixture(RICH_VCD, "rich-types.vcd");
        let host = WaveformExprHost::open(fixture.path()).expect("fixture should open");

        let error = host
            .resolved_signal_for_handle(SignalHandle(999))
            .expect_err("unknown handle should fail");
        assert_eq!(
            error.to_string(),
            "fatal: internal: unknown signal handle 999"
        );

        let error = host
            .signal_type(SignalHandle(999))
            .expect_err("type should fail");
        assert_eq!(error.code, "HOST-UNKNOWN-SIGNAL");

        let error = host
            .sample_value(SignalHandle(999), 0)
            .expect_err("sample should fail");
        assert_eq!(error.code, "HOST-UNKNOWN-SIGNAL");

        let error = host
            .event_occurred(SignalHandle(999), 0)
            .expect_err("event lookup should fail");
        assert_eq!(error.code, "HOST-UNKNOWN-SIGNAL");
    }

    fn fixture_path(filename: &str) -> std::path::PathBuf {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for directory in ["generated", "hand"] {
            let path = root
                .join("tests")
                .join("fixtures")
                .join(directory)
                .join(filename);
            if path.exists() {
                return path;
            }
        }
        root.join("tests")
            .join("fixtures")
            .join("generated")
            .join(filename)
    }

    fn write_fixture(contents: &str, suffix: &str) -> NamedTempFile {
        let fixture = NamedTempFile::with_suffix(suffix).expect("temp fixture should create");
        fs::write(fixture.path(), contents).expect("fixture should write");
        fixture
    }
}

#[cfg(test)]
mod selector_binding_tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::WaveformExprHost;
    use crate::expr::{
        ExprValuePayload, bind_logical_expr_ast, eval_logical_expr_at, parse_logical_expr_ast,
    };
    use crate::waveform::Waveform;

    #[test]
    fn exact_indexed_declarations_are_terminal_or_take_priority_over_expression_bits() {
        for (declarations, expected) in [
            (
                "$var wire 1 # bus[0] $end\n$var wire 1 $ bus[0] $end\n",
                None,
            ),
            ("$var wire 1 # bus[0] $end\n", Some("1")),
            ("", Some("0")),
        ] {
            let source = format!(
                "$timescale 1ns $end\n$scope module top $end\n$var wire 2 ! bus $end\n{declarations}$upscope $end\n$enddefinitions $end\n#0\nb00 !\n1#\n0$\n"
            );
            // Only write value records for declarations present in this input.
            let source = if declarations.is_empty() {
                source.replace("1#\n0$\n", "")
            } else if expected.is_some() {
                source.replace("0$\n", "")
            } else {
                source
            };
            let file = tempfile::NamedTempFile::with_suffix(".vcd").unwrap();
            std::fs::write(file.path(), source).unwrap();
            for (scope, operand) in [(Some("top"), "bus[0]"), (None, "top.bus[0]")] {
                let waveform = Rc::new(RefCell::new(Waveform::open(file.path()).unwrap()));
                let host = WaveformExprHost::from_shared_scoped(waveform, scope);
                let ast = parse_logical_expr_ast(operand).unwrap();
                let bound = bind_logical_expr_ast(&ast, &host);
                if let Some(expected) = expected {
                    let value = eval_logical_expr_at(&bound.unwrap(), &host, 0).unwrap();
                    assert!(
                        matches!(value.payload, ExprValuePayload::Integral { ref bits, .. } if bits == expected)
                    );
                } else {
                    let error = bound.unwrap_err();
                    assert_eq!(error.code, "HOST-SIGNAL-ERROR");
                    assert!(error.message.contains("ambiguous"));
                }
            }
        }
    }
}
