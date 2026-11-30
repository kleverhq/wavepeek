//! Waveform adapter used by the engine layer.
//!
//! Canonical path policy:
//! - Paths are emitted as dot-separated full hierarchy paths.
//! - Scope traversal and depth follow hierarchy components, not path punctuation.
//! - Exact Ondas components use round-trippable canonical quoting.

pub(crate) mod expr_host;
pub(crate) mod expr_query;
mod ondas_backend;
mod ondas_error;
pub(crate) mod selection;
mod types;

use std::cell::RefCell;
#[cfg(test)]
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::ReportProgress;
use crate::error::WavepeekError;
use crate::expr::SampledValue;

#[cfg(test)]
pub(crate) use types::{EXCLUDED_SCOPE_KIND_ALIASES, EXCLUDED_SIGNAL_KIND_ALIASES, SampledSignal};

pub(crate) use types::{
    ExprResolvedSignal, RawSignal, RawValue, ResolvedSignal, STABLE_SCOPE_KIND_ALIASES,
    STABLE_SIGNAL_KIND_ALIASES, SampledSignalState, ScopeEntry, SignalEntry, SignalListing,
    WaveformMetadata,
};

pub struct Waveform<'report> {
    backend: ondas_backend::OndasBackend,
    report: ReportProgress<'report>,
}

impl std::fmt::Debug for Waveform<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Waveform")
            .field("backend", &self.backend)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy)]
enum SignalLookupKind {
    Direct,
    Raw,
    Expression,
}

const MAX_SIGNAL_SUGGESTIONS: usize = 5;

#[derive(Clone)]
struct InvocationWaveform {
    path: PathBuf,
    bytes: Arc<[u8]>,
}

thread_local! {
    static INVOCATION_WAVEFORM: RefCell<Option<InvocationWaveform>> = const { RefCell::new(None) };
}

#[cfg(any(test, target_arch = "wasm32"))]
struct InvocationWaveformGuard(Option<InvocationWaveform>);

#[cfg(any(test, target_arch = "wasm32"))]
impl Drop for InvocationWaveformGuard {
    fn drop(&mut self) {
        INVOCATION_WAVEFORM.with(|slot| slot.replace(self.0.take()));
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn with_waveform_bytes<T>(
    path: PathBuf,
    bytes: Arc<[u8]>,
    run: impl FnOnce() -> T,
) -> T {
    // ponytail: one slot matches the browser's one-worker execution model; thread explicit input
    // through engine commands only if concurrent invocations become a real requirement.
    let previous =
        INVOCATION_WAVEFORM.with(|slot| slot.replace(Some(InvocationWaveform { path, bytes })));
    let guard = InvocationWaveformGuard(previous);
    let result = run();
    drop(guard);
    result
}

#[cfg(test)]
fn require_values(sampled: Vec<SampledSignalState>) -> Result<Vec<SampledSignal>, WavepeekError> {
    sampled
        .into_iter()
        .map(|entry| {
            let bits = entry.bits.ok_or_else(|| missing_raw_value(&entry.path))?;
            Ok(SampledSignal {
                path: entry.path,
                width: entry.width,
                bits,
            })
        })
        .collect()
}

pub(crate) fn missing_raw_value(path: &str) -> WavepeekError {
    WavepeekError::Signal(format!(
        "signal '{path}' has no value at or before requested time"
    ))
}

pub(crate) fn normalize_raw_bits(text: String) -> String {
    if text
        .bytes()
        .all(|byte| matches!(byte, b'0' | b'1' | b'x' | b'z'))
    {
        return text;
    }
    let mut bytes = text.into_bytes();
    for byte in &mut bytes {
        *byte = crate::logic::four_state(char::from(*byte)) as u8;
    }
    String::from_utf8(bytes).expect("four-state logic is ASCII")
}

fn invocation_waveform(path: &Path) -> Option<Arc<[u8]>> {
    INVOCATION_WAVEFORM.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|source| source.path == path)
            .map(|source| Arc::clone(&source.bytes))
    })
}

#[cfg(test)]
impl Waveform<'static> {
    pub fn open(path: &Path) -> Result<Self, WavepeekError> {
        Self::open_with_progress(path, &|_| {})
    }
}

impl<'report> Waveform<'report> {
    pub fn open_with_progress(
        path: &Path,
        report: ReportProgress<'report>,
    ) -> Result<Self, WavepeekError> {
        let result = if let Some(bytes) = invocation_waveform(path) {
            ondas_backend::OndasBackend::open_bytes(path, bytes)
        } else {
            ondas_backend::OndasBackend::open(path)
        };
        result.map(|backend| Self { backend, report })
    }

    pub(crate) fn backend_name(&self) -> &'static str {
        self.backend.backend_name()
    }

    pub(crate) fn format_name(&self) -> &'static str {
        self.backend.format_name()
    }

    pub fn metadata(&self) -> Result<WaveformMetadata, WavepeekError> {
        self.backend.metadata()
    }

    pub(crate) fn read_metadata(path: &Path) -> Result<WaveformMetadata, WavepeekError> {
        if invocation_waveform(path).is_some() {
            return Self::open_with_progress(path, &|_| {})?.metadata();
        }
        ondas_backend::OndasBackend::read_metadata(path)
    }

    pub fn scopes_depth_first(
        &self,
        max_depth: Option<usize>,
    ) -> Result<Vec<ScopeEntry>, WavepeekError> {
        self.backend.scopes_depth_first(max_depth)
    }

    pub fn signals_in_scope(&self, scope_path: &str) -> Result<Vec<SignalEntry>, WavepeekError> {
        self.backend.signals_in_scope(scope_path)
    }

    pub(crate) fn matching_signals(
        &self,
        matches: impl Fn(&str, &str) -> bool,
    ) -> Vec<SignalEntry> {
        self.backend.matching_signals(matches)
    }

    pub(crate) fn signals_in_scope_report(
        &self,
        scope_path: &str,
    ) -> Result<SignalListing, WavepeekError> {
        self.backend.signals_in_scope_report(scope_path)
    }

    #[cfg(test)]
    pub fn signals_in_scope_recursive(
        &self,
        scope_path: &str,
        max_depth: Option<usize>,
    ) -> Result<Vec<SignalEntry>, WavepeekError> {
        Ok(self
            .signals_in_scope_recursive_report(scope_path, max_depth)?
            .entries)
    }

    pub(crate) fn signals_in_scope_recursive_report(
        &self,
        scope_path: &str,
        max_depth: Option<usize>,
    ) -> Result<SignalListing, WavepeekError> {
        self.backend
            .signals_in_scope_recursive_report(scope_path, max_depth)
    }

    #[cfg(test)]
    pub fn sample_signals_at_time(
        &mut self,
        canonical_paths: &[String],
        query_time_raw: u64,
    ) -> Result<Vec<SampledSignal>, WavepeekError> {
        let (unique_paths, projection) = duplicate_preserving_projection(canonical_paths);
        let resolved = self.resolve_signals(&unique_paths)?;
        let sampled_unique = self.sample_resolved_at_time(&resolved, query_time_raw)?;
        Ok(projection
            .iter()
            .map(|unique_idx| sampled_unique[*unique_idx].clone())
            .collect())
    }

    #[cfg(test)]
    pub fn sample_resolved_at_time(
        &mut self,
        resolved: &[ResolvedSignal],
        query_time_raw: u64,
    ) -> Result<Vec<SampledSignal>, WavepeekError> {
        let sampled = self.sample_resolved_optional(resolved, query_time_raw)?;
        require_values(sampled)
    }

    pub(crate) fn raw_samples_at(
        &mut self,
        resolved: &[RawSignal],
        query_times_raw: &[u64],
    ) -> Result<Vec<Vec<RawValue>>, WavepeekError> {
        self.backend.raw_samples_at(resolved, query_times_raw)
    }

    pub fn resolve_signals(
        &self,
        canonical_paths: &[String],
    ) -> Result<Vec<ResolvedSignal>, WavepeekError> {
        self.backend.resolve_signals(canonical_paths)
    }

    pub(crate) fn resolve_raw_signal_with_diagnostic(
        &self,
        selector: &str,
        scope: Option<&str>,
        integral_only: bool,
    ) -> Result<RawSignal, WavepeekError> {
        let kind = if integral_only {
            SignalLookupKind::Direct
        } else {
            SignalLookupKind::Raw
        };
        self.backend
            .resolve_raw_signal(selector, scope, integral_only)
            .map_err(|error| self.missing_signal_diagnostic(selector, scope, kind, true, error))
    }

    pub(crate) fn resolve_expr_signal(
        &self,
        canonical_path: &str,
    ) -> Result<ExprResolvedSignal, WavepeekError> {
        self.backend
            .resolve_expr_signal(canonical_path, None)
            .map_err(ondas_backend::SignalResolutionError::into_error)
    }

    pub(crate) fn resolve_typed_signal_with_diagnostic(
        &self,
        input: &str,
        selector: &ondas::SignalSelector,
        scope: Option<&str>,
    ) -> Result<ResolvedSignal, WavepeekError> {
        self.backend
            .resolve_typed_signal(selector, scope)
            .map_err(|error| {
                self.missing_signal_diagnostic(input, scope, SignalLookupKind::Direct, false, error)
            })
    }

    pub(crate) fn canonical_scope(
        &self,
        path: &ondas::HierarchyPath,
    ) -> Result<ondas::HierarchyPath, WavepeekError> {
        self.backend.canonical_scope(path)
    }

    pub(crate) fn validate_scope(&self, input: &str) -> Result<(), WavepeekError> {
        self.backend.validate_scope(input)
    }

    pub(crate) fn resolve_expr_signal_with_diagnostic(
        &self,
        selector: &str,
        scope: Option<&str>,
    ) -> Result<ExprResolvedSignal, WavepeekError> {
        self.backend
            .resolve_expr_signal(selector, scope)
            .map_err(|error| {
                self.missing_signal_diagnostic(
                    selector,
                    scope,
                    SignalLookupKind::Expression,
                    true,
                    error,
                )
            })
    }

    fn missing_signal_diagnostic(
        &self,
        query_name: &str,
        scope: Option<&str>,
        kind: SignalLookupKind,
        recursive: bool,
        failure: ondas_backend::SignalResolutionError,
    ) -> WavepeekError {
        let ondas_backend::SignalResolutionError::NotFound(path) = &failure else {
            return failure.into_error();
        };
        (self.report)("finding similar signal names");
        let Ok(listing) = self.signal_candidates(scope, recursive) else {
            return failure.into_error();
        };
        let leaf = path.components().last();
        let basename = leaf.map(selection::component_spelling).unwrap_or_default();
        let basename_chars = ondas::HierarchyPath::from_components(leaf)
            .to_string()
            .chars()
            .collect::<Vec<_>>();
        let max_distance = if basename_chars.len() <= 3 { 1 } else { 2 };
        let mut candidates = Vec::with_capacity(MAX_SIGNAL_SUGGESTIONS);
        for entry in listing.entries {
            let Some(distance) = levenshtein_with_limit(
                basename_chars.as_slice(),
                entry.name.as_str(),
                max_distance,
            ) else {
                continue;
            };
            let canonical = entry.path.to_string();
            let display = display_signal_path(&canonical, scope);
            if (!recursive && scope.is_some() && display.contains('.'))
                || !self.signal_candidate_is_resolvable(&canonical, kind)
            {
                continue;
            }
            candidates.push((distance, display.to_owned()));
            candidates.sort_unstable();
            candidates.truncate(MAX_SIGNAL_SUGGESTIONS);
        }
        let mut message = match scope {
            Some(scope) => format!("signal '{query_name}' not found under scope '{scope}'"),
            None => format!("signal '{query_name}' not found in dump"),
        };
        if candidates.is_empty() {
            return WavepeekError::SignalNotFound(format!(
                "{message}\nno dumped signal with basename '{basename}'; the RTL declaration may be optimized, aliased, or not dumped"
            ));
        }

        let exact_count = candidates.partition_point(|(distance, _)| *distance == 0);
        let (exact, similar) = candidates.split_at(exact_count);
        for (heading, group) in [
            ("\nExact signal name matches:", exact),
            ("\nSimilar signal names:", similar),
        ] {
            if group.is_empty() {
                continue;
            }
            message.push_str(heading);
            for (_, path) in group {
                message.push_str("\n  ");
                message.push_str(path);
            }
        }
        WavepeekError::SignalNotFound(message)
    }

    fn signal_candidate_is_resolvable(&self, path: &String, kind: SignalLookupKind) -> bool {
        let Ok(_) = self.resolve_expr_signal(path) else {
            return false;
        };
        match kind {
            SignalLookupKind::Direct => self.resolve_signals(std::slice::from_ref(path)).is_ok(),
            SignalLookupKind::Raw | SignalLookupKind::Expression => true,
        }
    }

    fn signal_candidates(
        &self,
        scope: Option<&str>,
        recursive: bool,
    ) -> Result<SignalListing, WavepeekError> {
        if let Some(scope) = scope {
            return if recursive {
                self.signals_in_scope_recursive_report(scope, None)
            } else {
                self.signals_in_scope_report(scope)
            };
        }

        let mut listing = SignalListing {
            entries: Vec::new(),
            omitted_ambiguous_paths: Vec::new(),
        };
        for root in self.scopes_depth_first(Some(0))? {
            let root_listing =
                self.signals_in_scope_recursive_report(&root.path.to_string(), None)?;
            listing.entries.extend(root_listing.entries);
            listing
                .omitted_ambiguous_paths
                .extend(root_listing.omitted_ambiguous_paths);
        }
        Ok(listing)
    }

    #[cfg(test)]
    pub fn sample_resolved_optional(
        &mut self,
        resolved: &[ResolvedSignal],
        query_time_raw: u64,
    ) -> Result<Vec<SampledSignalState>, WavepeekError> {
        self.backend
            .sample_resolved_optional(resolved, query_time_raw)
    }

    pub(crate) fn sample_expr_value(
        &mut self,
        resolved: &ExprResolvedSignal,
        query_time_raw: u64,
    ) -> Result<SampledValue, WavepeekError> {
        self.backend.sample_expr_value(resolved, query_time_raw)
    }

    pub(crate) fn query_expressions(
        &mut self,
        query: &expr_query::ExpressionQuery,
        range: std::ops::RangeInclusive<u64>,
        initialize: bool,
        visitor: impl FnMut(
            &dyn expr_host::RuntimeExpressionHost,
            expr_query::ExpressionQueryTick,
        ) -> Result<std::ops::ControlFlow<()>, WavepeekError>,
    ) -> Result<(), WavepeekError> {
        self.backend
            .query_expressions(query, range, initialize, visitor)
    }

    pub(crate) fn expr_event_occurred(
        &mut self,
        resolved: &ExprResolvedSignal,
        query_time_raw: u64,
    ) -> Result<bool, WavepeekError> {
        self.backend.expr_event_occurred(resolved, query_time_raw)
    }
}

pub(crate) fn display_signal_path<'a>(canonical_path: &'a str, scope: Option<&str>) -> &'a str {
    let scope = scope.map(|scope| {
        ondas::HierarchyPath::parse(scope)
            .map(|path| path.to_string())
            .unwrap_or_else(|_| scope.to_string())
    });
    scope
        .as_deref()
        .and_then(|scope| canonical_path.strip_prefix(scope))
        .and_then(|path| path.strip_prefix('.'))
        .unwrap_or(canonical_path)
}

fn levenshtein_with_limit(left: &[char], right: &str, limit: usize) -> Option<usize> {
    let right_len = right.chars().count();
    if left.len().abs_diff(right_len) > limit {
        return None;
    }
    let right = right.chars().collect::<Vec<_>>();

    let mut previous = (0..=right.len()).collect::<Vec<_>>();
    let mut current = vec![0; right.len() + 1];
    for (left_index, left_char) in left.iter().enumerate() {
        current[0] = left_index + 1;
        for (right_index, right_char) in right.iter().enumerate() {
            current[right_index + 1] = (previous[right_index + 1] + 1)
                .min(current[right_index] + 1)
                .min(previous[right_index] + usize::from(left_char != right_char));
        }
        if current.iter().copied().min().unwrap_or(usize::MAX) > limit {
            return None;
        }
        std::mem::swap(&mut previous, &mut current);
    }

    (previous[right.len()] <= limit).then_some(previous[right.len()])
}

#[cfg(test)]
fn duplicate_preserving_projection(canonical_paths: &[String]) -> (Vec<String>, Vec<usize>) {
    let mut unique_paths = Vec::with_capacity(canonical_paths.len());
    let mut projection = Vec::with_capacity(canonical_paths.len());
    let mut seen = HashMap::with_capacity(canonical_paths.len());

    for path in canonical_paths {
        if let Some(&idx) = seen.get(path.as_str()) {
            projection.push(idx);
            continue;
        }

        let idx = unique_paths.len();
        unique_paths.push(path.clone());
        seen.insert(path.as_str(), idx);
        projection.push(idx);
    }

    (unique_paths, projection)
}
