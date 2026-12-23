Prüfe in `/home/user/xyan/xy.ai.workbench/libs/openapi/filter_spec.py` warum `parameters` entfernt wird und wie ich über die Config behalten kann.

```yaml
    Function:
      description: A tool that can be used by the model.
      type: object
      properties:
        type:
          const: function
        name:
          description: The name of the function.
          type: string
        description:
          description: A description of the function.
          type: string
        parameters:
          description: |-
            The JSON Schema for the function's parameters.

            Supports a subset of JSON Schema. `minLength`, `maxLength`,
            `minProperties`, `maxProperties`, `uniqueItems`, `contains`,
            `minContains`, and `maxContains` are ignored and not enforced.
```
SystemInit:  id=cfaf4972-afd8-476a-b3d5-b4c1c9de8407, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Control Request:
```yaml
id: 7ac0-17-0
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/libs/openapi/filter_spec.py
  reason: Outline filter_spec.py to understand structure
```
/answer 7ac0-17-0 allow
Control Request:
```yaml
id: 7ac0-18-17
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/libs/openapi/filter_spec.py
        nodes:
        - id: module_docstring
          excert: '"""Generischer Filter fuer OpenAPI-YAML-Specs.'
        - id: ewsiKc|2hgZFo
          excert: import sys
        - id: OR9ZIf|9KRt4J
          excert: "REF_RE = re.compile('^#/components/([a-zA-Z]+)/(.+)$')"
        - id: split_pointer
          excert: "def _split_pointer(pointer: str) -> list[str]:"
        - id: walk_apply
          excert: "def _walk_apply(node, segments: list[str], op: str, value=None) -> None:"
        - id: apply_leaf
          excert: "def _apply_leaf(node, key: str, op: str, value) -> None:"
        - id: op_delete
          excert: "def op_delete(spec: dict, pointer: str) -> None:"
        - id: op_set
          excert: "def op_set(spec: dict, pointer: str, value) -> None:"
        - id: resolve_pointer
          excert: "def _resolve_pointer(node, segments: list[str]):"
        - id: op_delete_refs
          excert: "def op_delete_refs(spec: dict, pointer: str, values: list[str]) -> None:"
          docstring: "Entfernt Eintraege aus einer Liste (z.B. oneOf/anyOf), deren $ref-Ziel (letztes…"
        - id: KzKycj|bCXpRd
          excert: "_ANNOTATION_KEYS = {'title', 'description', 'default', 'example', 'examples', '…"
        - id: prune_refs
          excert: "def _prune_refs(node, target: str) -> bool:"
          docstring: "Entfernt rekursiv jedes Vorkommen von {'$ref': target} aus node. Dict-Keys, der…"
        - id: op_strip_refs
          excert: "def op_strip_refs(spec: dict, values: list[str]) -> None:"
          docstring: Entfernt alle eingehenden Referenzen auf die genannten Schemas. Die Schemas sel…
        - id: op_keep_paths
          excert: "def op_keep_paths(spec: dict, values: list[str]) -> None:"
        - id: op_delete_paths
          excert: "def op_delete_paths(spec: dict, values: list[str]) -> None:"
        - id: ref_exists
          excert: "def _ref_exists(components: dict, ref: str) -> bool:"
        - id: prune_discriminator_mappings
          excert: "def _prune_discriminator_mappings(node, keep) -> None:"
          docstring: Removes discriminator mapping entries whose target ref fails `keep`. Mapping va…
        - id: collect_refs
          excert: "def _collect_refs(node, refs: set[str]) -> None:"
        - id: prune_empty_properties
          excert: "def _prune_empty_properties(node) -> None:"
          docstring: Removes optional properties that only carry annotations (e.g. just a title).
        - id: op_prune_orphan_schemas
          excert: "def op_prune_orphan_schemas(spec: dict) -> None:"
        - id: strip_vendor_extensions
          excert: "def _strip_vendor_extensions(node) -> None:"
        - id: op_strip_vendor_extensions
          excert: "def op_strip_vendor_extensions(spec: dict) -> None:"
        - id: strip_operation_tags
          excert: "def _strip_operation_tags(node) -> None:"
        - id: op_strip_tags
          excert: "def op_strip_tags(spec: dict) -> None:"
        - id: gI2d0k|XwT5fH
          excert: "OPS = {"
        - id: filter_spec
          excert: "def filter_spec(config_path: Path, output_path: Path) -> None:"
        - id: main
          excert: "def main() -> None:"
        - id: nmZoXZ|LQFRim
          excert: "if __name__ == '__main__':"
```
/answer 7ac0-18-17 allow
Control Request:
```yaml
id: 7ac0-19-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/libs/openapi
    pattern: parameters
    intent: survey
    limit: 50
    file_include_mask:
    - '*.py'
    - '*.yaml'
    - '*.yml'
    - '*.json'
    - '*.toml'
  reason: Find where parameters is handled/removed
```
/answer 7ac0-19-0 allow
Control Request:
```yaml
id: 7ac0-1a-19
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/libs/openapi
```
/answer 7ac0-1a-19 allow
ReasoningToken: 66
Control Request:
```yaml
id: 7ac0-1b-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/libs/openapi/filter_spec.py
    ids:
    - module_docstring
    - KzKycj|bCXpRd
    - prune_empty_properties
    - op_prune_orphan_schemas
    - OPS
    - filter_spec
  reason: "Read the nodes likely responsible for removing annotation-only properties, plus the driver and docstring"
```
/answer 7ac0-1b-0 allow
Control Request:
```yaml
id: 7ac0-1c-1b
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/libs/openapi/filter_spec.py
        nodes:
        - id: module_docstring
          type: module_docstring
          code: |-
            """Generischer Filter fuer OpenAPI-YAML-Specs.

            Wendet eine Liste providerunabhaengiger Operationen auf eine Basis-Spec an,
            um daraus eine reduzierte Spec fuer die Client-Generierung zu erzeugen.

            Aufruf:
                filter_spec.py <filter-config.yaml> <output-spec.yaml>

            Filter-Config-Format (YAML):
                base: openai.yaml            # relativ zu diesem Script-Verzeichnis
                ops:
                  - op: keep-paths
                    values: ["/responses", "/responses/{response_id}"]
                  - op: delete-path
                    values: ["/v1/messages/batches/{message_batch_id}?beta=true"]n      - op: delete
                    pointer: "/components/schemas/*/properties/summary"
                  - op: set
                    pointer: "/components/schemas/ReasoningEffort/anyOf/0/enum"
                    value: [low, high, max]
                  - op: prune-orphan-schemas

            Pointer-Segmente sind JSON-Pointer-artig ("/" getrennt), das Segment "*"
            matcht dabei jeden Schluessel/Index auf dieser Ebene.
            """
        - id: KzKycj|bCXpRd
          type: statements
          code: "_ANNOTATION_KEYS = {'title', 'description', 'default', 'example', 'examples', 'deprecated', 'readOnly', 'writeOnly'}"
        - id: prune_empty_properties
          type: FunctionDef
          code: |-
            def _prune_empty_properties(node) -> None:
                """Removes optional properties that only carry annotations (e.g. just a title)."""
                if isinstance(node, dict):
                    properties = node.get('properties')
                    if isinstance(properties, dict):
                        required = node.get('required')
                        required = required if isinstance(required, list) else []
                        for name, prop in list(properties.items()):
                            if isinstance(prop, dict) and name not in required and (set(prop) <= _ANNOTATION_KEYS):
                                del properties[name]
                    for value in node.values():
                        _prune_empty_properties(value)
                elif isinstance(node, list):
                    for item in node:
                        _prune_empty_properties(item)
        - id: op_prune_orphan_schemas
          type: FunctionDef
          code: |-
            def op_prune_orphan_schemas(spec: dict) -> None:
                components = spec.get('components', {})
                _prune_empty_properties(spec)
                used: dict[str, set[str]] = {section: set() for section in COMPONENT_SECTIONS}
                pending: set[str] = set()
                _collect_refs(spec.get('paths', {}), pending)
                _collect_refs(spec.get('security', []), pending)
                seen: set[str] = set()
                while pending:
                    ref = pending.pop()
                    if ref in seen:
                        continue
                    seen.add(ref)
                    match = REF_RE.match(ref)
                    if not match:
                        continue
                    section, name = (match.group(1), match.group(2))
                    if section not in used:
                        continue
                    used[section].add(name)
                    node = components.get(section, {}).get(name)
                    if node is not None:
                        more: set[str] = set()
                        _collect_refs(node, more)
                        pending |= more - seen
                for section in COMPONENT_SECTIONS:
                    if section in components:
                        components[section] = {name: schema for name,
                                               schema in components[section].items() if name in used[section]}
                    spec['components'] = components
                _prune_discriminator_mappings(spec, lambda ref: _ref_exists(components, ref))
        - id: filter_spec
          type: FunctionDef
          code: |-
            def filter_spec(config_path: Path, output_path: Path) -> None:
                config = yaml.safe_load(config_path.read_text())
                base_path = Path(__file__).parent / config['base']
                spec = yaml.safe_load(base_path.read_text())
                for op_conf in config.get('ops', []):
                    op_name = op_conf['op']
                    handler = OPS.get(op_name)
                    if handler is None:
                        raise ValueError(f'Unbekannte Filter-Operation: {op_name}')
                    handler(spec, op_conf)
                output_path.parent.mkdir(parents=True, exist_ok=True)
                output_path.write_text(yaml.safe_dump(spec, sort_keys=False, allow_unicode=True))
        warnings:
        - No node matched 'OPS'.
```
/answer 7ac0-1c-1b allow
ReasoningToken: 82
Control Request:
```yaml
id: 7ac0-1d-0
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/libs/openapi/filter_spec.py
    regexp: "^OPS = \\{"
    node_type: statements|Assign
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/libs/openapi
    pattern: "prune-orphan-schemas|op: set|Function"
    intent: survey
    limit: 30
    file_exclude_mask:
    - openai.yaml
    - '*.lock'
  reason: Read OPS registry and find filter configs using prune-orphan-schemas
```
/answer 7ac0-1d-0 allow
Control Request:
```yaml
id: 7ac0-1e-1d
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/libs/openapi
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/libs/openapi/filter_spec.py
        nodes: no match
```
/answer 7ac0-1e-1d allow
Control Request:
```yaml
id: 7ac0-1f-0
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/libs/openapi/filter_spec.py
    ids:
    - gI2d0k|XwT5fH
    - op_set
    - op_delete
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/libs/openapi
    pattern: prune-orphan-schemas
    intent: locate_for_edit
    limit: 20
  reason: Read OPS node by id and list config files in the openapi dir
```
/answer 7ac0-1f-0 allow
Control Request:
```yaml
id: 7ac0-20-1f
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/libs/openapi
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/libs/openapi/filter_spec.py
        nodes:
        - id: gI2d0k|XwT5fH
          type: statements
          code: |-
            OPS = {
                'keep-paths': lambda spec,
                o: op_keep_paths(
                    spec,
                    o['values']),
                'delete-path': lambda spec,
                o: op_delete_paths(
                    spec,
                    o['values']),
                'delete': lambda spec,
                o: op_delete(
                    spec,
                    o['pointer']),
                'set': lambda spec,
                o: op_set(
                    spec,
                    o['pointer'],
                    o['value']),
                'prune-orphan-schemas': lambda spec,
                o: op_prune_orphan_schemas(spec),
                'strip-tags': lambda spec,
                o: op_strip_tags(spec),
                'strip-vendor-extensions': lambda spec,
                o: op_strip_vendor_extensions(spec),
                'delete-refs': lambda spec,
                o: op_delete_refs(
                    spec,
                    o['pointer'],
                    o['values']),
                'strip-refs': lambda spec,
                o: op_strip_refs(
                    spec,
                    o['values'])}
        - id: op_set
          type: FunctionDef
          code: |-
            def op_set(spec: dict, pointer: str, value) -> None:
                _walk_apply(spec, _split_pointer(pointer), 'set', value)
        - id: op_delete
          type: FunctionDef
          code: |-
            def op_delete(spec: dict, pointer: str) -> None:
                _walk_apply(spec, _split_pointer(pointer), 'delete')
```
/answer 7ac0-20-1f allow
ReasoningToken: 71
Control Request:
```yaml
id: 7ac0-21-0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: prune-orphan-schemas
    intent: survey
    limit: 20
    dir_exclude_mask:
    - node_modules
    - .git
    - .venv
    file_include_mask:
    - '*.yaml'
    - '*.yml'
  reason: Locate filter config files that use prune-orphan-schemas
```
/answer 7ac0-21-0 allow
Control Request:
```yaml
id: 7ac0-22-21
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
```
/answer 7ac0-22-21 allow
Result Stats: id=cfaf4972-afd8-476a-b3d5-b4c1c9de8407, total: 14880, in: 12, out: 2879, reason: 33, read: 46587, write: 11989, start: 1798017012284, end: 1798017021983, time: 9615, total: 30690, control: 84, recv: 268
ReasoningToken: 33
`parameters` wird nicht durch eine eigene Regel entfernt. Der Grund ist `_prune_empty_properties`, das `prune-orphan-schemas` aufruft.

## Ursache

`op_prune_orphan_schemas` ruft als Erstes `_prune_empty_properties(spec)` auf. Die Funktion löscht jede Property, die zwei Bedingungen erfüllt:

```python
_ANNOTATION_KEYS = {'title', 'description', 'default', 'example', 'examples',
                    'deprecated', 'readOnly', 'writeOnly'}

if isinstance(prop, dict) and name not in required and (set(prop) <= _ANNOTATION_KEYS):
    del properties[name]
```

- Die Property steht nicht in `required`.
- Alle ihre Keys sind Annotation-Keys. Sie hat also keinen `type`, kein `$ref`, kein `oneOf` und keine anderen strukturellen Keys.

Dein `Function.parameters` im Beispiel hat nur `description`. Der Typ fehlt, weil die Spec an dieser Stelle gekürzt ist oder der Typ vorher entfernt wurde. Damit gilt die Property als leer und wird gelöscht. Das gilt nur, wenn die Config `prune-orphan-schemas` enthält. Das Pruning läuft nach den Ops, die vor `prune-orphan-schemas` stehen.

Die Config-Datei selbst habe ich nicht gefunden, weil die Suche nichts geliefert hat. Ich habe deshalb nicht geprüft, ob dort zusätzlich ein `delete` auf `parameters` steht. Die Property kann also auch durch ein explizites `delete` verschwinden.

## Wie du `parameters` über die Config behältst

Es gibt keinen Schalter für `_prune_empty_properties`. Du kannst `parameters` aber auf zwei Wegen strukturell nicht leer machen.

**Option 1: `set` vor `prune-orphan-schemas`.** Das ist die einfachste Lösung.

```yaml
ops:
  # ... andere ops ...
  - op: set
    pointer: "/components/schemas/Function/properties/parameters/type"
    value: object
  - op: prune-orphan-schemas
```

Ob `set` einen fehlenden Key anlegt, hängt von `_apply_leaf` ab. Ich habe diese Funktion nicht gelesen. Wenn `set` nur bestehende Keys überschreibt, nimm stattdessen `set` auf `/components/schemas/Function/properties/parameters` mit einem ganzen Dict als `value`:

```yaml
  - op: set
    pointer: "/components/schemas/Function/properties/parameters"
    value:
      type: object
      additionalProperties: true
      description: The JSON Schema for the function's parameters.
```

Das ist für den Client-Generator meist sinnvoll, weil `parameters` ein freies JSON-Schema ist.

**Option 2: `required`.** Du kannst `parameters` per `set` in `required` von `Function` aufnehmen. Das ändert aber das Verhalten des generierten Clients, denn das Feld wird dann Pflicht. Ich würde Option 1 bevorzugen.

## Alternative im Code

Falls du solche Properties generell behalten willst, kannst du in `_prune_empty_properties` einen Config-Parameter einführen, zum Beispiel `keep-empty-properties: [parameters]`. Dafür müsste `OPS['prune-orphan-schemas']` das `o`-Dict durchreichen. Aktuell wird es ignoriert (`lambda spec, o: op_prune_orphan_schemas(spec)`). Sag Bescheid, wenn ich das einbauen soll.
