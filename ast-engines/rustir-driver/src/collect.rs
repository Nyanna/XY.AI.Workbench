use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use rustc_driver::{Callbacks, Compilation};
use rustc_hir::def::{CtorOf, DefKind, Res};
use rustc_hir::def_id::{DefId, LOCAL_CRATE};
use rustc_hir::intravisit::{self, Visitor};
use rustc_interface::interface::Compiler;
use rustc_middle::hir::nested_filter;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeckResults};
use rustc_span::Span;
use crate::render::{render_aliases, render_edges};
use rustc_hir::{
    BodyId, Expr, HirId, ImplItemId, Item, ItemKind, Node, Pat, PathSegment, QPath,
    TyKind,
};
use crate::naming::impl_name;
pub struct Collect {
    prefix: String,
    out: String,
}
impl Collect {
    pub fn new(prefix: String, out: String) -> Self {
        Self { prefix, out }
    }
}
impl Callbacks for Collect {
    fn after_analysis<'tcx>(
        &mut self,
        _compiler: &Compiler,
        tcx: TyCtxt<'tcx>,
    ) -> Compilation {
        let (edges, aliases) = gather(tcx, &self.prefix);
        let text = render_edges(&edges) + &render_aliases(&aliases);
        if let Err(error) = std::fs::write(&self.out, text) {
            eprintln!("rustir-driver: cannot write {}: {error}", self.out);
        }
        Compilation::Continue
    }
}
struct References<'tcx> {
    tcx: TyCtxt<'tcx>,
    found: Vec<DefId>,
    spelled: Vec<(String, DefId)>,
    variants: Vec<DefId>,
    results: Option<&'tcx TypeckResults<'tcx>>,
    skip_members: bool,
}
impl<'tcx> References<'tcx> {
    fn new(tcx: TyCtxt<'tcx>, skip_members: bool) -> Self {
        Self {
            tcx,
            found: Vec::new(),
            spelled: Vec::new(),
            variants: Vec::new(),
            results: None,
            skip_members,
        }
    }
    fn push(&mut self, id: DefId) {
        if !self.found.contains(&id) {
            self.found.push(id);
        }
    }
    fn note_macros(&mut self, span: Span) {
        let mut site = span;
        let mut outermost = None;
        while site.from_expansion() {
            let data = site.ctxt().outer_expn_data();
            if data.macro_def_id.is_some() {
                outermost = data.macro_def_id;
            }
            site = data.call_site;
        }
        if let Some(mac) = outermost {
            self.push(mac);
        }
    }
    fn push_at(&mut self, id: DefId, span: Span) {
        self.note_macros(span);
        if span.from_expansion() && !id.is_local() {
            return;
        }
        self.push(id);
    }
    fn record_resolved(&mut self, hir_id: HirId, span: Span) {
        let resolved = self
            .results
            .and_then(|results| results.type_dependent_def_id(hir_id));
        if let Some(id) = resolved {
            self.push_at(id, span);
        }
    }
    fn record_inferred(&mut self, hir_id: HirId, span: Span) {
        let Some(ty) = self.results.and_then(|results| results.node_type_opt(hir_id))
        else {
            return;
        };
        for argument in ty.walk() {
            let ty::GenericArgKind::Type(inner) = argument.kind() else { continue };
            if let ty::Adt(definition, _) = inner.kind() {
                if definition.did().is_local() {
                    self.push_at(definition.did(), span);
                }
            }
        }
    }
}
impl<'tcx> Visitor<'tcx> for References<'tcx> {
    type NestedFilter = nested_filter::All;
    fn maybe_tcx(&mut self) -> TyCtxt<'tcx> {
        self.tcx
    }
    fn visit_nested_impl_item(&mut self, id: ImplItemId) {
        if !self.skip_members {
            let item = self.tcx.hir_impl_item(id);
            self.visit_impl_item(item);
        }
    }
    fn visit_path(&mut self, path: &rustc_hir::Path<'tcx>, _id: HirId) {
        if let Res::Def(_, id) = path.res {
            if id.is_local() {
                self.push_at(id, path.span);
            } else {
                self.note_macros(path.span);
            }
        }
        if let Some(first) = path
            .segments
            .first()
            .filter(|_| !path.span.from_expansion())
        {
            match first.res {
                Res::Def(DefKind::Mod, id) if !id.is_local() && !id.is_crate_root() => {
                    self.push(id);
                }
                Res::Def(
                    DefKind::Variant | DefKind::Ctor(CtorOf::Variant, _),
                    id,
                ) if !id.is_local() => self.variants.push(id),
                Res::Def(_, id) if !id.is_local() && !id.is_crate_root() => self.push(id),
                _ => {}
            }
        }
        intravisit::walk_path(self, path);
    }
    fn visit_path_segment(&mut self, segment: &'tcx PathSegment<'tcx>) {
        if !segment.ident.span.from_expansion() {
            if let Res::Def(_, id) = segment.res {
                self.spelled.push((segment.ident.name.to_string(), id));
            }
        }
        intravisit::walk_path_segment(self, segment);
    }
    fn visit_nested_body(&mut self, id: BodyId) {
        let tcx = self.tcx;
        let owner = tcx.hir_body_owner_def_id(id);
        let previous = self.results.replace(tcx.typeck(owner));
        let body = tcx.hir_body(id);
        self.visit_body(body);
        self.results = previous;
    }
    fn visit_expr(&mut self, expr: &'tcx Expr<'tcx>) {
        self.note_macros(expr.span);
        self.record_resolved(expr.hir_id, expr.span);
        self.record_inferred(expr.hir_id, expr.span);
        intravisit::walk_expr(self, expr);
    }
    fn visit_pat(&mut self, pat: &'tcx Pat<'tcx>) {
        self.note_macros(pat.span);
        self.record_resolved(pat.hir_id, pat.span);
        self.record_inferred(pat.hir_id, pat.span);
        intravisit::walk_pat(self, pat);
    }
}
type Edges = BTreeMap<String, BTreeSet<String>>;
type Aliases = BTreeMap<String, BTreeSet<(String, String)>>;
fn gather(tcx: TyCtxt<'_>, prefix: &str) -> (Edges, Aliases) {
    let mut edges = Edges::new();
    let mut aliases = Aliases::new();
    let paths = importable_paths(tcx);
    for item_id in tcx.hir_free_items() {
        let item = tcx.hir_item(item_id);
        let def_id = item.owner_id.def_id.to_def_id();
        if matches!(item.kind, ItemKind::Impl(_)) && inside_body(tcx, def_id) {
            continue;
        }
        let scope = match item.kind {
            ItemKind::Impl(_) => tcx.parent(def_id),
            _ => def_id,
        };
        if !in_prefix(&local_path(tcx, scope), prefix) {
            continue;
        }
        if matches!(item.kind, ItemKind::Impl(_)) && !item.span.from_expansion() {
            if let Some(name) = impl_name_of(tcx, def_id) {
                gather_impl(tcx, prefix, &paths, item, &name, &mut edges, &mut aliases);
                continue;
            }
        }
        let mut references = References::new(tcx, false);
        references.visit_item(item);
        let owner = match item.kind {
            ItemKind::Impl(_) => impl_owner(tcx, def_id, &references.found),
            _ if is_object(tcx, def_id) => Some(tcx.item_name(def_id).to_string()),
            _ => None,
        };
        let Some(owner) = owner else { continue };
        record(tcx, prefix, &paths, &owner, &references, &mut edges, &mut aliases);
    }
    (edges, aliases)
}
fn gather_impl<'tcx>(
    tcx: TyCtxt<'tcx>,
    prefix: &str,
    paths: &Importable,
    item: &'tcx Item<'tcx>,
    name: &str,
    edges: &mut Edges,
    aliases: &mut Aliases,
) {
    let mut header = References::new(tcx, true);
    header.visit_item(item);
    record(tcx, prefix, paths, name, &header, edges, aliases);
    let impl_id = item.owner_id.def_id.to_def_id();
    for member in tcx.associated_item_def_ids(impl_id) {
        let Some(local) = member.as_local() else { continue };
        if tcx.opt_rpitit_info(*member).is_some() {
            continue;
        }
        let Node::ImplItem(impl_item) = tcx.hir_node_by_def_id(local) else {
            continue;
        };
        let mut references = References::new(tcx, false);
        references.visit_impl_item(impl_item);
        let owner = format!("{name}::{}", tcx.item_name(* member));
        record(tcx, prefix, paths, &owner, &references, edges, aliases);
        edges.entry(owner).or_default().insert(name.to_string());
    }
}
fn record(
    tcx: TyCtxt<'_>,
    prefix: &str,
    paths: &Importable,
    owner: &str,
    references: &References<'_>,
    edges: &mut Edges,
    aliases: &mut Aliases,
) {
    let entry = edges.entry(owner.to_string()).or_default();
    for target in &references.found {
        if let Some(name) = dependency_name(tcx, *target, prefix, paths) {
            if name != owner {
                entry.insert(name);
            }
        }
    }
    for variant in &references.variants {
        let variant = match tcx.def_kind(*variant) {
            DefKind::Ctor(..) => tcx.parent(*variant),
            _ => *variant,
        };
        if let Some(path) = external_path(tcx, variant, paths) {
            entry.insert(path);
        }
    }
    for (spelled, id) in &references.spelled {
        if let Some(module) = aliased_module(tcx, *id, spelled, prefix) {
            aliases
                .entry(owner.to_string())
                .or_default()
                .insert((module, spelled.clone()));
        } else if let Some(target) = aliased_target(tcx, *id, spelled, prefix) {
            aliases
                .entry(owner.to_string())
                .or_default()
                .insert((target, spelled.clone()));
        } else if let Some(renamed) = external_rename(tcx, *id, spelled, paths) {
            entry.insert(renamed);
        }
    }
}
fn impl_name_of(tcx: TyCtxt<'_>, impl_id: DefId) -> Option<String> {
    let item = tcx.hir_expect_item(impl_id.as_local()?);
    let ItemKind::Impl(block) = item.kind else {
        return None;
    };
    let map = tcx.sess.source_map();
    let target = map.span_to_snippet(block.self_ty.span).ok()?;
    let head = map.span_to_snippet(item.span.until(block.self_ty.span)).ok()?;
    Some(impl_name(&head, &target))
}
fn is_member(tcx: TyCtxt<'_>, id: DefId) -> bool {
    if !id.is_local()
        || !matches!(
            tcx.def_kind(id), DefKind::AssocFn | DefKind::AssocConst | DefKind::AssocTy
        )
    {
        return false;
    }
    let parent = tcx.parent(id);
    matches!(tcx.def_kind(parent), DefKind::Impl { .. })
        && !tcx.def_span(parent).from_expansion() && !inside_body(tcx, parent)
        && impl_name_of(tcx, parent).is_some()
}
fn member_name(tcx: TyCtxt<'_>, id: DefId) -> Option<String> {
    let owner = impl_name_of(tcx, tcx.parent(id))?;
    Some(format!("{owner}::{}", tcx.item_name(id)))
}
fn aliased_module(
    tcx: TyCtxt<'_>,
    id: DefId,
    spelled: &str,
    prefix: &str,
) -> Option<String> {
    if !id.is_local() || id.is_crate_root() || !matches!(tcx.def_kind(id), DefKind::Mod)
        || matches!(spelled, "crate" | "self" | "super")
    {
        return None;
    }
    let name = tcx.item_name(id).to_string();
    (name != spelled && in_prefix(&local_path(tcx, id), prefix)).then_some(name)
}
fn aliased_target(
    tcx: TyCtxt<'_>,
    id: DefId,
    spelled: &str,
    prefix: &str,
) -> Option<String> {
    let target = match tcx.def_kind(id) {
        DefKind::Ctor(CtorOf::Struct, _) => tcx.parent(id),
        _ => id,
    };
    if !target.is_local() || item_of(tcx, target) != Some(target) {
        return None;
    }
    let name = tcx.item_name(target).to_string();
    (name != spelled && in_prefix(&local_path(tcx, target), prefix)).then_some(name)
}
fn inside_body(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    let mut id = def_id;
    while let Some(parent) = tcx.opt_parent(id) {
        if matches!(
            tcx.def_kind(parent), DefKind::Fn | DefKind::AssocFn | DefKind::Closure
        ) {
            return true;
        }
        id = parent;
    }
    false
}
fn is_object(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    let kind_matches = matches!(
        tcx.def_kind(def_id), DefKind::Struct | DefKind::Enum | DefKind::Union |
        DefKind::Trait | DefKind::TyAlias | DefKind::Fn | DefKind::Const |
        DefKind::Static { .. }
    );
    kind_matches && matches!(tcx.def_kind(tcx.parent(def_id)), DefKind::Mod)
}
fn local_path(tcx: TyCtxt<'_>, def_id: DefId) -> String {
    let path = tcx.def_path_str(def_id);
    let crate_prefix = format!("{}::", tcx.crate_name(LOCAL_CRATE));
    path.strip_prefix("crate::")
        .or_else(|| path.strip_prefix(crate_prefix.as_str()))
        .unwrap_or(&path)
        .to_string()
}
fn in_prefix(path: &str, prefix: &str) -> bool {
    prefix.is_empty() || path == prefix || path.starts_with(&format!("{prefix}::"))
}
fn adt_of(ty: Ty<'_>) -> Option<DefId> {
    match ty.kind() {
        ty::Adt(definition, _) => Some(definition.did()),
        ty::Ref(_, inner, _) => adt_of(*inner),
        _ => None,
    }
}
fn alias_self(tcx: TyCtxt<'_>, impl_id: DefId) -> Option<DefId> {
    let ItemKind::Impl(block) = tcx.hir_expect_item(impl_id.as_local()?).kind else {
        return None;
    };
    match block.self_ty.kind {
        TyKind::Path(QPath::Resolved(None, path)) => {
            match path.res {
                Res::Def(DefKind::TyAlias, id) if id.is_local() => Some(id),
                _ => None,
            }
        }
        _ => None,
    }
}
fn impl_anchor(tcx: TyCtxt<'_>, impl_id: DefId) -> Option<DefId> {
    if let Some(alias) = alias_self(tcx, impl_id) {
        return Some(alias);
    }
    let self_ty = tcx.type_of(impl_id).skip_binder();
    if let Some(adt) = adt_of(self_ty).filter(|id| id.is_local()) {
        return Some(adt);
    }
    if tcx.impl_is_of_trait(impl_id) {
        Some(tcx.impl_trait_id(impl_id)).filter(|id| id.is_local())
    } else {
        None
    }
}
fn impl_owner(tcx: TyCtxt<'_>, impl_id: DefId, references: &[DefId]) -> Option<String> {
    let anchor = impl_anchor(tcx, impl_id);
    if let Some(anchor) = anchor {
        return Some(tcx.item_name(anchor).to_string());
    }
    references
        .iter()
        .filter_map(|id| item_of(tcx, *id))
        .filter(|id| id.is_local() && is_object(tcx, *id))
        .map(|id| tcx.item_name(id).to_string())
        .min()
}
fn is_external_foreign_function(tcx: TyCtxt<'_>, id: DefId) -> bool {
    !id.is_local() && matches!(tcx.def_kind(id), DefKind::Fn)
        && matches!(tcx.def_kind(tcx.parent(id)), DefKind::ForeignMod)
}
fn item_of(tcx: TyCtxt<'_>, mut id: DefId) -> Option<DefId> {
    loop {
        if is_member(tcx, id) {
            return Some(id);
        }
        match tcx.def_kind(id) {
            DefKind::Impl { .. } => return impl_anchor(tcx, id),
            DefKind::Fn if is_external_foreign_function(tcx, id) => return Some(id),
            DefKind::Struct
            | DefKind::Enum
            | DefKind::Union
            | DefKind::Trait
            | DefKind::TyAlias
            | DefKind::Fn
            | DefKind::Const
            | DefKind::Static { .. }
            | DefKind::ForeignTy => {
                let parent = tcx.parent(id);
                if matches!(tcx.def_kind(parent), DefKind::Mod) {
                    return Some(id);
                }
                id = parent;
            }
            DefKind::Variant
            | DefKind::Ctor(..)
            | DefKind::AssocFn
            | DefKind::AssocConst
            | DefKind::AssocTy
            | DefKind::Field
            | DefKind::Closure
            | DefKind::AnonConst => id = tcx.parent(id),
            _ => return None,
        }
    }
}
fn dependency_name(
    tcx: TyCtxt<'_>,
    def_id: DefId,
    prefix: &str,
    paths: &Importable,
) -> Option<String> {
    if matches!(tcx.def_kind(def_id), DefKind::Mod) {
        return external_path(tcx, def_id, paths);
    }
    if matches!(tcx.def_kind(def_id), DefKind::Macro(_)) {
        return external_macro(tcx, def_id, paths);
    }
    let item = item_of(tcx, def_id)?;
    if is_member(tcx, item) {
        let module = tcx.parent(tcx.parent(item));
        return in_prefix(&local_path(tcx, module), prefix)
            .then(|| member_name(tcx, item))
            .flatten();
    }
    if item.is_local() {
        let path = local_path(tcx, item);
        if in_prefix(&path, prefix) {
            Some(tcx.item_name(item).to_string())
        } else {
            Some(format!("crate::{path}"))
        }
    } else {
        external_path(tcx, item, paths)
    }
}
type Importable = HashMap<DefId, String>;
fn importable_paths(tcx: TyCtxt<'_>) -> Importable {
    let mut roots: Vec<_> = tcx
        .crates(())
        .iter()
        .copied()
        .filter(|krate| tcx.extern_crate(*krate).is_some_and(|found| found.is_direct()))
        .collect();
    roots
        .sort_by_key(|krate| match tcx.crate_name(*krate).as_str() {
            "std" => 0,
            "core" | "alloc" => 2,
            _ => 1,
        });
    let mut found = Importable::new();
    let mut queue = VecDeque::new();
    for krate in roots {
        queue.push_back((krate.as_def_id(), tcx.crate_name(krate).to_string()));
    }
    while let Some((module, prefix)) = queue.pop_front() {
        for child in tcx.module_children(module) {
            let Some(id) = child.res.opt_def_id() else { continue };
            if !child.vis.is_public() || found.contains_key(&id) {
                continue;
            }
            if tcx.lookup_stability(id).is_some_and(|stability| stability.is_unstable())
            {
                continue;
            }
            let path = format!("{prefix}::{}", child.ident.name);
            found.insert(id, path.clone());
            if matches!(tcx.def_kind(id), DefKind::Mod) {
                queue.push_back((id, path));
            }
        }
    }
    found
}
fn external_path(tcx: TyCtxt<'_>, def_id: DefId, paths: &Importable) -> Option<String> {
    if def_id.is_local() {
        return None;
    }
    if matches!(tcx.def_kind(def_id), DefKind::Variant) {
        let parent = external_path(tcx, tcx.parent(def_id), paths)?;
        return Some(format!("{parent}::{}", tcx.item_name(def_id)));
    }
    paths
        .get(&def_id)
        .cloned()
        .or_else(|| {
            if is_external_foreign_function(tcx, def_id) {
                return None;
            }
            Some(
                rustc_middle::ty::print::with_no_trimmed_paths!(tcx.def_path_str(def_id)),
            )
        })
}
fn external_macro(tcx: TyCtxt<'_>, def_id: DefId, paths: &Importable) -> Option<String> {
    if matches!(tcx.crate_name(def_id.krate).as_str(), "core" | "alloc" | "std") {
        let parent = tcx.parent(def_id);
        let in_prelude = parent.is_crate_root()
            || tcx
                .opt_item_name(parent)
                .is_some_and(|name| matches!(name.as_str(), "macros" | "builtin"));
        if in_prelude {
            return None;
        }
    }
    external_path(tcx, def_id, paths)
}
fn external_rename(
    tcx: TyCtxt<'_>,
    id: DefId,
    spelled: &str,
    paths: &Importable,
) -> Option<String> {
    if id.is_local() || spelled == "_" {
        return None;
    }
    if id.is_crate_root() {
        let name = tcx.crate_name(id.krate).to_string();
        if name == spelled {
            return None;
        }
        let path = paths.get(&id).cloned().unwrap_or(name);
        return Some(
            match path.rsplit("::").next() {
                Some(last) if last == spelled => path,
                _ => format!("{path} as {spelled}"),
            },
        );
    }
    let module = matches!(tcx.def_kind(id), DefKind::Mod);
    if !(module || item_of(tcx, id) == Some(id)) {
        return None;
    }
    if tcx.item_name(id).as_str() == spelled {
        return None;
    }
    external_path(tcx, id, paths).map(|path| format!("{path} as {spelled}"))
}
