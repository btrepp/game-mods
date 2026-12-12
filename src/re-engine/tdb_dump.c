// REFramework plugin: write every TDB method and field as "Type::name" to
// tdb_dump.txt in the game folder, so we can find the input code offline.
#include <stdio.h>
#include <windows.h>
#include "API.h"

static void type_name(const REFrameworkSDKData* sdk, REFrameworkTypeDefinitionHandle t, char* buf, unsigned int n) {
    unsigned int len = 0;
    buf[0] = 0;
    if (t == NULL || sdk->type_definition->get_full_name(t, buf, n, &len) != 0) snprintf(buf, n, "?");
}

__declspec(dllexport) bool reframework_plugin_initialize(const REFrameworkPluginInitializeParam* param) {
    const REFrameworkSDKData* sdk = param->sdk;
    REFrameworkTDBHandle tdb = sdk->functions->get_tdb();
    FILE* f = fopen("tdb_dump.txt", "w");
    if (f == NULL) return false;

    // Module base so function addresses can be mapped back onto PRAGMATA.exe offline.
    fprintf(f, "BASE %p\n", (void*)GetModuleHandleA(NULL));

    char tn[1024];
    unsigned int nm = sdk->tdb->get_num_methods(tdb);
    for (unsigned int i = 0; i < nm; ++i) {
        REFrameworkMethodHandle m = sdk->tdb->get_method(tdb, i);
        if (m == NULL) continue;
        const char* name = sdk->method->get_name(m);
        type_name(sdk, sdk->method->get_declaring_type(m), tn, sizeof(tn));
        fprintf(f, "M %s::%s%s @%p\n", tn, name ? name : "?", sdk->method->is_static(m) ? " [static]" : "",
                sdk->method->get_function(m));
    }
    unsigned int nf = sdk->tdb->get_num_fields(tdb);
    for (unsigned int i = 0; i < nf; ++i) {
        REFrameworkFieldHandle fl = sdk->tdb->get_field(tdb, i);
        if (fl == NULL) continue;
        const char* name = sdk->field->get_name(fl);
        type_name(sdk, sdk->field->get_declaring_type(fl), tn, sizeof(tn));
        fprintf(f, "F %s::%s +0x%x\n", tn, name ? name : "?", sdk->field->get_offset_from_base(fl));
    }
    fclose(f);
    return true;
}
