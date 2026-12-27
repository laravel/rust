import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';

function crate(directory, manifest) {
    mkdirSync(path.join(directory, 'src'), { recursive: true });
    writeFileSync(path.join(directory, 'src/lib.rs'), '');
    writeFileSync(path.join(directory, 'Cargo.toml'), manifest);
}

test('docs-path uses the Laravel dependency of the selected workspace member', (t) => {
    const root = realpathSync(mkdtempSync(path.join(tmpdir(), 'docs-path-')));
    t.after(() => rmSync(root, { recursive: true }));

    const workspace = path.join(root, 'workspace');

    for (const [member, version] of Object.entries({ legacy: '0.6.0', app: '0.7.0', next: '0.8.0' })) {
        crate(
            path.join(root, version),
            `package.name = "laravel-rust"
             package.version = "${version}"
             lib.name = "laravel"`,
        );
        crate(
            path.join(workspace, member),
            `package.name = "${member}"
             dependencies.laravel-rust.path = "../../${version}"`,
        );
    }

    writeFileSync(
        path.join(workspace, 'Cargo.toml'),
        `workspace.resolver = "3"
         workspace.members = ["legacy", "app", "next"]
         workspace.default-members = ["app"]`,
    );

    const script = path.join(import.meta.dirname, 'docs-path.mjs');
    const docs = (cwd) => execFileSync(process.execPath, [script], { cwd, encoding: 'utf8' }).trim();

    assert.equal(docs(workspace), path.join(root, '0.7.0/docs'));
    assert.equal(docs(path.join(workspace, 'next')), path.join(root, '0.8.0/docs'));
});
