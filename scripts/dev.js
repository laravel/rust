// Builds the application once per change, then restarts each given command, such as `serve queue:work`...
// A failed build leaves the previous processes running...
import { spawn } from 'node:child_process';
import { watch } from 'node:fs';
import { createInterface } from 'node:readline';

const commands = process.argv.slice(2);
const labelled = commands.length > 1;
let running = [];
let cargo = null;
let pending = false;
let timer = null;

watch('src', { recursive: true }, (_, file) => file?.endsWith('.rs') && schedule());
watch('database/migrations', (_, file) => file?.endsWith('.rs') && schedule());
watch('.', (_, file) => ['Cargo.toml', 'Cargo.lock', '.env'].includes(file) && schedule());

for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) {
    process.on(signal, async () => {
        cargo?.kill();
        await stop();
        process.exit(0);
    });
}

void rebuild();

function schedule() {
    clearTimeout(timer);
    timer = setTimeout(rebuild, 50);
}

async function rebuild() {
    if (cargo) {
        pending = true;
        return;
    }

    // Windows can't replace a running executable, so it stops the old processes first...
    if (process.platform === 'win32') {
        await stop();
    }

    const executable = await build();

    if (executable) {
        await stop();
        running = commands.map((command) => run(executable, command));
    } else if (running.length > 0) {
        console.error('Build failed, so the previous build keeps running.');
    }

    if (pending) {
        pending = false;
        void rebuild();
    }
}

function build() {
    return new Promise((resolve) => {
        let executable = null;

        cargo = spawn('cargo', ['build', '--message-format=json-render-diagnostics'], {
            stdio: ['ignore', 'pipe', 'inherit'],
        });

        createInterface({ input: cargo.stdout }).on('line', (line) => {
            const message = JSON.parse(line);

            if (message.reason === 'compiler-artifact' && message.target.kind.includes('bin')) {
                executable = message.executable;
            }
        });

        cargo.on('close', (code) => {
            cargo = null;
            resolve(code === 0 ? executable : null);
        });
    });
}

function run(executable, command) {
    const child = spawn(executable, [command], {
        stdio: ['ignore', labelled ? 'pipe' : 'inherit', labelled ? 'pipe' : 'inherit'],
    });

    if (labelled) {
        prefix(child.stdout, process.stdout, command);
        prefix(child.stderr, process.stderr, command);
    }

    child.on('exit', (code, signal) => {
        if (!child.stopping) {
            console.error(`${command} exited (${signal ?? `code ${code}`}); it starts again on the next change.`);
        }
    });

    return child;
}

function prefix(input, output, label) {
    createInterface({ input }).on('line', (line) => output.write(line ? `[${label}] ${line}\n` : '\n'));
}

// Waits for each process to shut down gracefully, killing any still running after five seconds...
function stop() {
    const stopping = running.map(
        (child) =>
            new Promise((resolve) => {
                if (child.exitCode !== null || child.signalCode !== null) {
                    return resolve();
                }

                const kill = setTimeout(() => child.kill('SIGKILL'), 5000);

                child.stopping = true;
                child.once('exit', () => {
                    clearTimeout(kill);
                    resolve();
                });
                child.kill('SIGTERM');
            }),
    );

    running = [];

    return Promise.all(stopping);
}
