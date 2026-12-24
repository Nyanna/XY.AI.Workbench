import { parseArgs } from 'node:util';
import { convertMarkdown, startAstServer } from './ast/engine/Main.ts';
import { JavaScriptConsoleServer } from './jsscript/JavaScriptConsoleServer.ts';

function port(value: string): number {
  const number = Number(value);
  if (!Number.isInteger(number) || number < 0 || number > 65535) throw new Error(`Invalid port: ${value}`);
  return number;
}

const { positionals: [command, consolePortArgument], values } = parseArgs({
  allowPositionals: true,
  options: { 'mcp-url': { type: 'string' } },
});
if (command === 'convert') {
  if (consolePortArgument === undefined) throw new Error('Usage: npm start -- convert <directory>');
  await convertMarkdown(consolePortArgument);
} else {
  const astPort = port(command ?? process.env['PORT'] ?? '8788');
  const consolePort = port(consolePortArgument ?? process.env['CONSOLE_PORT'] ?? '8790');
  if (astPort !== 0 && astPort === consolePort) throw new Error('The AST and JavaScript console ports must differ');
  const server = await new JavaScriptConsoleServer(undefined, values['mcp-url']).start(consolePort);
  try {
    await startAstServer(astPort, process.env['HOST'] ?? '127.0.0.1');
  } catch (error) {
    server.close();
    throw error;
  }
  const address = server.address();
  console.log(`JavaScript console listening on 127.0.0.1:${typeof address === 'object' && address ? address.port : consolePort}`);
}
