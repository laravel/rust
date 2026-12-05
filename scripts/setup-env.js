import { execFileSync } from 'node:child_process';
import { constants, copyFileSync, existsSync, readFileSync } from 'node:fs';
import { parseEnv } from 'node:util';

if (!existsSync('.env')) {
    copyFileSync('.env.example', '.env', constants.COPYFILE_EXCL);
}

const { APP_KEY } = parseEnv(readFileSync('.env', 'utf8'));
if (!APP_KEY && !process.env.APP_KEY) {
    execFileSync('cargo', ['run', '--', 'key:generate'], { stdio: 'inherit' });
}
