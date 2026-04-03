#!/usr/bin/env node

/**
 * setup-path.js
 * 
 * Comprehensive dependency setup for Media Hub
 * Handles: Node.js, Rust, Cargo, Python, yt-dlp, npm packages
 */

import path from 'path';
import os from 'os';
import { execSync } from 'child_process';

const pythonScriptsPath = path.join(
  os.homedir(),
  'AppData',
  'Local',
  'Python',
  'pythoncore-3.14-64',
  'Scripts'
);

// Helper to check if command exists
function commandExists(cmd) {
  try {
    execSync(`where ${cmd}`, { stdio: 'ignore' });
    return true;
  } catch {
    return false;
  }
}

console.log('\n📦 Media Hub Dependency Setup\n');

// 1. Check Node.js
if (commandExists('node')) {
  const nodeVersion = execSync('node --version', { encoding: 'utf8' }).trim();
  console.log(`✓ Node.js: ${nodeVersion}`);
} else {
  console.error('✗ Node.js not found. Download: https://nodejs.org/');
  process.exit(1);
}

// 2. Check npm
if (commandExists('npm')) {
  const npmVersion = execSync('npm --version', { encoding: 'utf8' }).trim();
  console.log(`✓ npm: v${npmVersion}`);
} else {
  console.error('✗ npm not found. Install Node.js from: https://nodejs.org/');
  process.exit(1);
}

// 3. Check Rust/Cargo
if (commandExists('cargo')) {
  const cargoVersion = execSync('cargo --version', { encoding: 'utf8' }).trim();
  console.log(`✓ Rust/Cargo: ${cargoVersion}`);
} else {
  console.error('✗ Rust/Cargo not found. Install from: https://rustup.rs/');
  process.exit(1);
}

// 4. Check Python
if (commandExists('python')) {
  const pythonVersion = execSync('python --version', { encoding: 'utf8' }).trim();
  console.log(`✓ Python: ${pythonVersion}`);
} else {
  console.error('✗ Python not found. Download: https://www.python.org/');
  process.exit(1);
}

// 5. Check yt-dlp
if (commandExists('yt-dlp')) {
  const ytdlpVersion = execSync('yt-dlp --version', { encoding: 'utf8' }).trim();
  console.log(`✓ yt-dlp: ${ytdlpVersion}`);
} else {
  console.warn('⚠ yt-dlp not found. Adding Python Scripts to PATH...');
  // Ensure Python Scripts dir is on PATH
  if (process.platform === 'win32') {
    const currentPath = process.env.PATH || '';
    if (!currentPath.includes(pythonScriptsPath)) {
      process.env.PATH = pythonScriptsPath + ';' + currentPath;
      console.log(`  Added: ${pythonScriptsPath}`);
    }
  }
}

// 6. Check npm packages installed
console.log('\n📚 Project Dependencies:');
if (commandExists('npm')) {
  try {
    execSync('npm list --depth=0', { stdio: 'pipe' });
    console.log('  ✓ All npm dependencies installed');
  } catch (e) {
    console.log('  ⚠ Some npm dependencies missing or invalid. Running: npm install...');
    try {
      execSync('npm install', { stdio: 'inherit' });
      console.log('  ✓ npm dependencies installed');
    } catch (installError) {
      console.error('  ✗ Failed to install npm dependencies');
      console.error(installError.message);
    }
  }
}

console.log('\n✅ Setup complete! Ready to run: npm run app\n');
