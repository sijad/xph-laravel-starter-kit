// Adds a template to an application, with the latest xph.
import { spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = join(dirname(fileURLToPath(import.meta.url)), '..');
export const languages = ['php', 'go', 'rust'];

/** Run a command, showing its output only when it fails. */
export function run(cwd, command, ...args) {
    return new Promise((done, fail) => {
        const child = spawn(command, args, { cwd, stdio: ['ignore', 'pipe', 'pipe'] });
        let output = '';
        child.stdout.on('data', (data) => (output += data));
        child.stderr.on('data', (data) => (output += data));
        child.on('error', fail);
        child.on('close', (code) =>
            code === 0 ? done(output) : fail(new Error(`${command} ${args.join(' ')} failed in ${cwd}\n${output}`)),
        );
    });
}

/** Which Laravel the application in a directory is. */
export function languageOf(app) {
    if (existsSync(join(app, 'artisan'))) return 'php';
    if (existsSync(join(app, 'go.mod'))) return 'go';
    if (existsSync(join(app, 'Cargo.toml'))) return 'rust';
    throw new Error(`No Laravel application in ${app}`);
}

/** Add the template of the application's language to it. */
export async function add(app) {
    const language = languageOf(app);
    await run(app, 'npm', 'install', '--save-dev', 'xph@latest', 'xph-laravel@latest', 'prettier-plugin-xph@latest');
    if (language === 'php')
        await run(app, 'composer', 'require', 'xph/laravel', 'laravel/fortify:^1.45', '--no-interaction');

    const template = join(root, 'templates', language);
    await run(app, 'npx', 'xph', 'init', `--template=${template}`, '--yes');
    await run(app, 'npm', 'install');

    if (language === 'php') {
        await run(app, 'npx', 'xph', 'build');
        await run(app, 'php', 'artisan', 'storage:link');
    }
    if (language === 'go') {
        await run(app, 'npx', 'xph', 'build');
        await run(app, 'go', 'get', 'github.com/sijad/xph/packages/xph-go@latest', 'golang.org/x/net@latest');
        await run(app, 'go', 'mod', 'tidy');
    }
    if (language === 'rust') await run(app, 'cargo', 'build');
}
