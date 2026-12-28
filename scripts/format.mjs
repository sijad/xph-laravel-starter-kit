// Formats every file of this repository, then updates the templates' copies of shared/.
// With --check, only tells whether that would change anything.
import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { root } from './application.mjs';
import { sync } from './sync.mjs';

const check = process.argv.includes('--check');

if (!existsSync(join(root, 'node_modules')) || !existsSync(join(root, 'vendor'))) {
    console.error('Run npm install and composer install first.');
    process.exit(1);
}

const rust = readdirSync(join(root, 'templates/rust'), { recursive: true })
    .filter((file) => file.endsWith('.rs'))
    .map((file) => join('templates/rust', file));

const formatters = {
    // The templates have their own configs, for the applications.
    Prettier: [
        'node_modules/.bin/prettier',
        '--config',
        '.prettierrc',
        check ? '--check' : '--write',
        '--log-level',
        'warn',
        '.',
    ],
    Pint: ['vendor/bin/pint', ...(check ? ['--test'] : []), 'templates/php'],
    gofmt: ['gofmt', check ? '-l' : '-w', 'templates/go'],
    rustfmt: ['rustfmt', '--edition', '2024', ...(check ? ['--check'] : []), ...rust],
};

let failed = false;
for (const [name, [command, ...args]] of Object.entries(formatters)) {
    const { status, error, stdout, stderr } = spawnSync(command, args, { cwd: root, encoding: 'utf8' });
    // gofmt lists files, but succeeds.
    const ok = !error && status === 0 && !(check && name === 'gofmt' && stdout);
    console.log(`${ok ? 'ok    ' : 'failed'}  ${name}`);
    if (!ok) console.error(error?.message ?? stdout + stderr);
    failed ||= !ok;
}

const changed = sync({ check });
for (const file of changed) console.log(`${check ? 'outdated' : 'updated'}  ${file}`);
if (failed || (check && changed.length)) process.exitCode = 1;
