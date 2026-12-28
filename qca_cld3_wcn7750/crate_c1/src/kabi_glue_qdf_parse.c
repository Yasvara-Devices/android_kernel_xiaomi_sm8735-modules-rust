/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_parse */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_parse.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_str.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_module_param_file_free(char * __kf_p0) {
    (qdf_module_param_file_free)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_qdf_module_param_file_read(const char * __kf_p0, char ** __kf_p1) {
    return (qdf_module_param_file_read)(__kf_p0, __kf_p1);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_str_len(const char * __kf_p0) {
    return (qdf_str_len)(__kf_p0);
}

char * __kabi_wrap_qca_cld3_wcn7750_c1_qdf_str_trim(char * __kf_p0) {
    return (qdf_str_trim)(__kf_p0);
}

/* TU qdf_parse | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
