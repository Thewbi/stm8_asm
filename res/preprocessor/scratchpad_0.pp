// res\C\samples\opengl\get_module_handle.c

// Get ModuleHandle (https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-getmodulehandlew)
//    mov  rcx, 0
//    call GetModuleHandleW
//    mov hInstance, rax

// HMODULE GetModuleHandleW(
//   [in, optional] LPCWSTR lpModuleName
// );
int GetModuleHandleW(char* lpModuleName);

int main() {

    //int module_handle = GetModuleHandleW("test");
    int module_handle = GetModuleHandleW(0);

    if (module_handle != 0) {
        return 0;
    }

    return module_handle;
}