@echo off
setlocal
set "HERE=%~dp0"
if "%HERE:~-1%"=="\" set "HERE=%HERE:~0,-1%"
if not exist "%HERE%\bin\impresario.exe" (
  echo install.cmd: "%HERE%\bin\impresario.exe" is missing; extract the whole archive first >&2
  exit /b 1
)
if not exist "%HERE%\bin\impresario-connector.exe" (
  echo install.cmd: "%HERE%\bin\impresario-connector.exe" is missing; extract the whole archive first >&2
  exit /b 1
)
"%HERE%\bin\impresario.exe" install --from "%HERE%" %*
exit /b %ERRORLEVEL%
