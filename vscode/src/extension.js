'use strict';
const path = require('path');
const vscode = require('vscode');
const { LanguageClient, TransportKind } = require('vscode-languageclient/node');

let client;

function activate(context) {
  const serverModule = context.asAbsolutePath(path.join('server', 'server.js'));
  const serverOptions = {
    run: { module: serverModule, transport: TransportKind.ipc },
    debug: { module: serverModule, transport: TransportKind.ipc, options: { execArgv: ['--nolazy', '--inspect=6009'] } }
  };
  const clientOptions = {
    documentSelector: [{ scheme: 'file', language: 'rjs' }],
    synchronize: { fileEvents: vscode.workspace.createFileSystemWatcher('**/*.{rjs,json}') }
  };
  client = new LanguageClient('rjsLanguageServer', 'RJS Language Server', serverOptions, clientOptions);
  context.subscriptions.push(client.start());
  context.subscriptions.push(vscode.commands.registerCommand('rjs.validate', async () => {
    const editor = vscode.window.activeTextEditor;
    if (editor && editor.document.languageId === 'rjs') {
      await client.sendRequest('rjs/validate', { uri: editor.document.uri.toString() });
    }
  }));
}

function deactivate() {
  return client ? client.stop() : undefined;
}

module.exports = { activate, deactivate };
