import { parse } from 'acorn';
import type { Node } from 'acorn';

type Range = { start: number; end: number };
type Syntax = Node & {
  body?: Syntax[];
  id?: Syntax;
  name?: string;
  kind?: string;
  declarations?: { id: Syntax; init: Syntax | null }[];
  expression?: Syntax;
  directive?: string;
  init?: Syntax;
  left?: Syntax;
  right?: Syntax;
  argument?: Syntax;
  value?: Syntax;
  elements?: (Syntax | null)[];
  properties?: Syntax[];
  await?: boolean;
};

type Edit = Range & { text: string };

function isNode(value: unknown): value is Syntax {
  return value !== null && typeof value === 'object' && 'type' in value && 'start' in value && 'end' in value;
}

function names(pattern: Syntax): string[] {
  switch (pattern.type) {
    case 'Identifier': return [pattern.name!];
    case 'AssignmentPattern': return names(pattern.left!);
    case 'RestElement': return names(pattern.argument!);
    case 'ArrayPattern': return pattern.elements!.flatMap(item => item ? names(item) : []);
    case 'ObjectPattern': return pattern.properties!.flatMap(item => names(item.value ?? item));
    default: throw new Error(`Unexpected binding pattern: ${pattern.type}`);
  }
}

export function wrapTopLevelAwait(source: string): string | undefined {
  const program = parse(source, {
    ecmaVersion: 'latest', allowAwaitOutsideFunction: true, allowHashBang: true,
  }) as unknown as Syntax;
  const statements = program.body!;
  const text = ({ start, end }: Range) => source.slice(start, end);
  const outside: string[] = [];
  const edits: Edit[] = [];
  let hasAwait = false;

  function visit(node: Syntax, parent?: Syntax): void {
    switch (node.type) {
      case 'AwaitExpression':
        hasAwait = true;
        break;
      case 'ForOfStatement':
        hasAwait ||= node.await === true;
        break;
      case 'FunctionDeclaration':
        if (parent === program) {
          outside.push(text(node));
          edits.push({ ...node, text: ';' });
        }
        return;
      case 'FunctionExpression':
      case 'ArrowFunctionExpression':
      case 'StaticBlock':
        return;
      case 'ClassDeclaration':
        if (parent === program) {
          outside.push(`let ${node.id!.name};`);
          edits.push({ ...node, text: `(${node.id!.name} = ${text(node)});` });
        }
        break;
      case 'VariableDeclaration':
        if (node.kind === 'var' || parent === program) {
          const bindings = node.declarations!.flatMap(declaration => names(declaration.id));
          outside.push(`${node.kind === 'var' ? 'var' : 'let'} ${bindings.join(', ')};`);
          const loopHead = parent?.left === node || parent?.init === node;
          const assignments = node.declarations!.flatMap(({ id, init }) => init
            ? [`(${text(id)} = (${text(init)}))`]
            : (parent?.left === node ? [text(id)] : []));
          edits.push({ ...node, text: assignments.join(', ') + (loopHead ? '' : ';') });
        }
        break;
    }
    for (const value of Object.values(node) as unknown[]) {
      if (isNode(value)) visit(value, node);
      else if (Array.isArray(value)) {
        for (const child of value) if (isNode(child)) visit(child, node);
      }
    }
  }

  visit(program);
  if (!hasAwait) return undefined;

  const last = statements.at(-1);
  if (last?.type === 'ExpressionStatement' && !last.directive) {
    edits.push({ ...last, text: `return { value: (${text(last.expression!)}) };` });
  }
  if (source.startsWith('#!')) {
    const end = source.indexOf('\n');
    edits.push({ start: 0, end: end < 0 ? source.length : end, text: '' });
  }
  let body = source;
  for (const edit of edits.sort((a, b) => b.start - a.start)) {
    body = body.slice(0, edit.start) + edit.text + body.slice(edit.end);
  }
  const directives: string[] = [];
  for (const statement of statements) {
    if (statement.directive === undefined) break;
    directives.push(text(statement.expression!) + ';');
  }
  return `${directives.join('\n')}\n${outside.join('\n')}\n(async () => {\n${body}\n})()`;
}
