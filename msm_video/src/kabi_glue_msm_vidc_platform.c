/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_platform */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_v4l2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_vb2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_control.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_fence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/hfi_packet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/venus_hfi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/sun/inc/msm_vidc_sun.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/variant/iris35/inc/msm_vidc_iris35.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/tuna/inc/msm_vidc_tuna.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/kera/inc/msm_vidc_kera.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/variant/iris33/inc/msm_vidc_iris33.h"

const char * __kabi_wrap_msm_video_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

void * __kabi_wrap_msm_video_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_video_is_8bit_colorformat(enum msm_vidc_colorformat_type __kf_p0) {
    return (is_8bit_colorformat)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_critical_priority_session(struct msm_vidc_inst * __kf_p0) {
    return (is_critical_priority_session)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_enc_slice_delivery_mode(struct msm_vidc_inst * __kf_p0) {
    return (is_enc_slice_delivery_mode)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_meta_cap(struct msm_vidc_inst * __kf_p0, u32 __kf_p1) {
    return (is_meta_cap)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_video_is_meta_rx_inp_enabled(struct msm_vidc_inst * __kf_p0, u32 __kf_p1) {
    return (is_meta_rx_inp_enabled)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_video_is_meta_rx_out_enabled(struct msm_vidc_inst * __kf_p0, u32 __kf_p1) {
    return (is_meta_rx_out_enabled)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_video_is_meta_tx_inp_enabled(struct msm_vidc_inst * __kf_p0, u32 __kf_p1) {
    return (is_meta_tx_inp_enabled)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_msm_video_readl_relaxed(const volatile void * __kf_p0) {
    return (readl_relaxed)(__kf_p0);
}

/* TU msm_vidc_platform | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
