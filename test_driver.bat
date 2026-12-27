REM @ECHO OFF

REM https://stackoverflow.com/questions/3942265/errorlevel-in-a-for-loop-windows-batch
setlocal EnableDelayedExpansion

call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat" x64

REM cls

REM load the test files to compile from a list which is contained within the test_files.txt
REM test_files.txt is contained in the same folder as the test_driver.bat (this file)
set "listfile=%~dp0test_files.txt"

for /f "usebackq eol=# tokens=* delims=" %%L in ("%listfile%") do (

    REM echo "deleting files ..."
    if exist build\main.asm del build\main.asm
    if exist build\main.obj del build\main.obj
    if exist build\main.exe del build\main.exe

    REM echo "compiling ..."
    REM echo %%L
    call "target\debug\rust_pest_asm.exe" -i %%L
    REM echo "compiling done."

    REM echo "assembling ..."
    REM https://learn.microsoft.com/en-us/cpp/assembler/masm/ml-and-ml64-command-line-reference?view=msvc-170
    REM /c only assemble, no linking
    REM /Fl build\main.lst
    call ml64.exe /Fo build\main.obj /c build\main.asm >NUL 2>&1
    REM echo "assembling done."

    REM echo "linking ..."
    REM call link.exe /SUBSYSTEM:console /LARGEADDRESSAWARE:NO /ENTRY:main /OUT:build\main.exe build\main.obj >NUL 2>&1
    call link.exe /SUBSYSTEM:console /LARGEADDRESSAWARE:NO /ENTRY:main /OUT:build\main.exe /SUBSYSTEM:CONSOLE kernel32.lib user32.lib gdi32.lib winspool.lib comdlg32.lib advapi32.lib shell32.lib ole32.lib oleaut32.lib uuid.lib odbc32.lib odbccp32.lib ucrt.lib res\glew-2.3.1\lib\Release\x64\glew32s.lib build\main.obj >NUL 2>&1
    REM echo "linking done."

    REM echo "executing ..."
    call build\main.exe
    REM echo "executing done."

    REM IF "!errorlevel!" == "0" ( echo [SUCCESS] %%L ) ELSE ( echo [FAILURE] %%L & EXIT /b )
    IF "!errorlevel!" == "0" ( echo [SUCCESS] %%L ) ELSE ( echo [FAILURE] %%L )
)





REM if exist build\main.asm del build\main.asm
REM if exist build\main.obj del build\main.obj
REM if exist build\main.exe del build\main.exe

echo [DONE]

REM res\C\samples\c_samples\function_call_0.c
REM res\C\samples\c_samples\function_call_1.c
REM
REM res\C\samples\c_samples\linked_list_0.c
REM res\C\samples\c_samples\linked_list_1.c
REM res\C\samples\c_samples\linked_list_without_malloc.c
REM
REM res\C\samples\c_samples\printf_0.c
REM res\C\samples\c_samples\printf_1.c
REM res\C\samples\c_samples\printf_2.c
REM
REM
REM
REM
REM
REM res\C\samples\c_samples\variadic_parameter_0.c
REM
REM
REM
REM res\C\samples\c_samples\quicksort_2.c
REM res\C\samples\c_samples\quicksort.c
REM
REM
REM res\C\samples\c_samples\struct_0.c
REM res\C\samples\c_samples\struct_1.c
REM res\C\samples\c_samples\struct_2.c
REM res\C\samples\c_samples\struct_3.c
REM res\C\samples\c_samples\struct_4.c
REM res\C\samples\c_samples\struct_6.c
REM res\C\samples\c_samples\struct_7.c
REM res\C\samples\c_samples\struct_8.c
REM res\C\samples\c_samples\struct_9.c
REM res\C\samples\c_samples\struct_10.c
REM res\C\samples\c_samples\struct_11.c
REM res\C\samples\c_samples\struct_12.c
REM res\C\samples\c_samples\struct_field_access_arrow_0.c
REM res\C\samples\c_samples\struct_field_access_arrow_1.c
REM res\C\samples\c_samples\struct_field_access_dot_0.c
REM res\C\samples\c_samples\struct_field_access_dot_1.c
REM res\C\samples\c_samples\struct_field_access_dot_2.c
REM res\C\samples\c_samples\struct_field_assignment_dot_0.c
REM res\C\samples\c_samples\struct_field_assignment_dot_1.c
REM res\C\samples\c_samples\struct_field_assignment_ptr_0.c
REM res\C\samples\c_samples\struct_field_assignment_ptr_1.c
REM res\C\samples\c_samples\struct_field_getAddress_0.c
REM res\C\samples\c_samples\struct_initializer_0.c
REM res\C\samples\c_samples\struct_initializer_1.c
REM res\C\samples\c_samples\struct_pointer_0.c
REM res\C\samples\c_samples\struct_recursive_0.c
REM
REM
REM
REM res\C\samples\c_samples\swap.c
REM
REM
REM
REM
REM
REM
REM
REM
REM





REM  REM Windows environment variables max out around 8,191 characters per command
REM
REM  set "files="
REM  set "files=%files% res\C\samples\c_sample_2\array_max.c"
REM  REM set "files=%files% res\C\samples\c_sample_2\digit_by_digit_sqrt_1.c"
REM  REM set "files=%files% res\C\samples\c_sample_2\factorial_iterative.c"
REM  REM set "files=%files% res\C\samples\c_sample_2\fibonacci_iterative.c"
REM  REM set "files=%files% res\C\samples\c_sample_2\vector_len_1.c"
REM
REM  cls
REM
REM  for %%L in (%files%) do (
REM
REM      echo "deleting files ..."
REM      if exist build\main.asm del build\main.asm
REM      if exist build\main.obj del build\main.obj
REM      if exist build\main.exe del build\main.exe
REM
REM      echo "compiling ..."
REM      echo %%L
REM      call "target\debug\rust_pest_asm.exe" -i %%L
REM
REM      REM https://learn.microsoft.com/en-us/cpp/assembler/masm/ml-and-ml64-command-line-reference?view=msvc-170
REM      REM /c only assemble, no linking
REM      REM /Fl build\main.lst
REM      call ml64.exe /Fo build\main.obj /c build\main.asm >NUL 2>&1
REM
REM      REM call link.exe /SUBSYSTEM:console /LARGEADDRESSAWARE:NO /ENTRY:main /OUT:build\main.exe build\main.obj >NUL 2>&1
REM      call link.exe /SUBSYSTEM:console /LARGEADDRESSAWARE:NO /ENTRY:main /OUT:build\main.exe /SUBSYSTEM:CONSOLE kernel32.lib user32.lib gdi32.lib winspool.lib comdlg32.lib advapi32.lib shell32.lib ole32.lib oleaut32.lib uuid.lib odbc32.lib odbccp32.lib ucrt.lib build\main.obj >NUL 2>&1
REM      call build\main.exe
REM
REM      REM IF "!errorlevel!" == "0" ( echo [SUCCESS] %%L ) ELSE ( echo [FAILURE] %%L & EXIT /b )
REM      IF "!errorlevel!" == "0" ( echo [SUCCESS] %%L ) ELSE ( echo [FAILURE] %%L )
REM  )