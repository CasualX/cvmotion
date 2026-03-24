@echo off
setlocal

pushd "%~dp0"
if errorlevel 1 exit /b 1

cargo build --target wasm32-unknown-unknown --release
if errorlevel 1 (
	popd
	exit /b 1
)

copy /Y "..\target\wasm32-unknown-unknown\release\cvmotion.wasm" "html\cvmotion.wasm" >nul
if errorlevel 1 (
	popd
	exit /b 1
)

echo Copied html\cvmotion.wasm
popd