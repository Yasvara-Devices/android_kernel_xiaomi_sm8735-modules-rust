/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_driver */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_media_info.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_control.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vdec.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_venc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_fence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/venus_hfi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/venus_hfi_response.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_events.h"

u64 __kabi_wrap_msm_video_div64_u64(u64 __kf_p0, u64 __kf_p1) {
    return (div64_u64)(__kf_p0, __kf_p1);
}

struct inode * __kabi_wrap_msm_video_file_inode(const struct file * __kf_p0) {
    return (file_inode)(__kf_p0);
}

unsigned long __kabi_wrap_msm_video_file_ref_read(file_ref_t * __kf_p0) {
    return (file_ref_read)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_image_encode_session(struct msm_vidc_inst * __kf_p0) {
    return (is_image_encode_session)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_input_buffer(enum msm_vidc_buffer_type __kf_p0) {
    return (is_input_buffer)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_internal_buffer(enum msm_vidc_buffer_type __kf_p0) {
    return (is_internal_buffer)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_meta_enabled(struct msm_vidc_inst * __kf_p0, unsigned int __kf_p1) {
    return (is_meta_enabled)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_video_is_secure_region(enum msm_vidc_buffer_region __kf_p0) {
    return (is_secure_region)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_secure_session(struct msm_vidc_inst * __kf_p0) {
    return (is_secure_session)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_stats_enabled(void) {
    return (is_stats_enabled)();
}

bool __kabi_wrap_msm_video_is_ts_reorder_allowed(struct msm_vidc_inst * __kf_p0) {
    return (is_ts_reorder_allowed)(__kf_p0);
}

int __kabi_wrap_msm_video_kref_get_unless_zero(struct kref * __kf_p0) {
    return (kref_get_unless_zero)(__kf_p0);
}

int __kabi_wrap_msm_video_kref_put(struct kref * __kf_p0, void (*__kf_p1)(struct kref *)) {
    return (kref_put)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_video_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_video_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_video_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

void __kabi_wrap_msm_video_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_msm_video_list_is_first(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_first)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_video_list_move_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_move_tail)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_video_schedule_delayed_work(struct delayed_work * __kf_p0, unsigned long __kf_p1) {
    return (schedule_delayed_work)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_video_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_msm_video_t21_trace_msm_v4l2_vidc_buffer_event_log(struct msm_vidc_inst * __kf_p0, const char * __kf_p1, const char * __kf_p2, struct msm_vidc_buffer * __kf_p3, unsigned long __kf_p4, long __kf_p5) {
    (trace_msm_v4l2_vidc_buffer_event_log)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_asm_msm_video_msm_vidc_driver_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_video/../msm_video/driver/vidc/src/msm_vidc_driver.c\"; .popsection; .long 14472b - .; .short 2887; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_vidc_driver | 22 static-inline wrappers | 1 asm helpers | tracepoints=false */
