/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_smmu_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/msm_dma_iommu_mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/genalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/secure_buffer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/include/uapi/camera/media/cam_req_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/camera_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"

struct page * __kabi_wrap_camera_c0_alloc_pages_noprof(gfp_t __kf_p0, unsigned int __kf_p1) {
    return (alloc_pages_noprof)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_camera_c0_atomic64_add_return(s64 __kf_p0, atomic64_t * __kf_p1) {
    return (atomic64_add_return)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_camera_c0_atomic64_read(const atomic64_t * __kf_p0) {
    return (atomic64_read)(__kf_p0);
}

void __kabi_wrap_camera_c0_atomic64_set(atomic64_t * __kf_p0, s64 __kf_p1) {
    (atomic64_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_bitmap_clear(unsigned long * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (bitmap_clear)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_camera_c0_bitmap_find_next_zero_area(unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2, unsigned int __kf_p3, unsigned long __kf_p4) {
    return (bitmap_find_next_zero_area)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_camera_c0_bitmap_set(unsigned long * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (bitmap_set)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_camera_c0_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_camera_c0_dma_set_mask_and_coherent(struct device * __kf_p0, u64 __kf_p1) {
    return (dma_set_mask_and_coherent)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_dma_set_max_seg_size(struct device * __kf_p0, unsigned int __kf_p1) {
    (dma_set_max_seg_size)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_dma_set_seg_boundary(struct device * __kf_p0, unsigned long __kf_p1) {
    (dma_set_seg_boundary)(__kf_p0, __kf_p1);
}

int __kabi_wrap_camera_c0_gen_pool_add(struct gen_pool * __kf_p0, unsigned long __kf_p1, size_t __kf_p2, int __kf_p3) {
    return (gen_pool_add)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

unsigned long __kabi_wrap_camera_c0_gen_pool_alloc(struct gen_pool * __kf_p0, size_t __kf_p1) {
    return (gen_pool_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_gen_pool_free(struct gen_pool * __kf_p0, unsigned long __kf_p1, size_t __kf_p2) {
    (gen_pool_free)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_camera_c0_get_order(unsigned long __kf_p0) {
    return (get_order)(__kf_p0);
}

void __kabi_wrap_camera_c0_kref_get(struct kref * __kf_p0) {
    (kref_get)(__kf_p0);
}

int __kabi_wrap_camera_c0_list_empty_careful(const struct list_head * __kf_p0) {
    return (list_empty_careful)(__kf_p0);
}

bool __kabi_wrap_camera_c0_refcount_dec_and_test(refcount_t * __kf_p0) {
    return (refcount_dec_and_test)(__kf_p0);
}

struct scatterlist * __kabi_wrap_camera_c0_sg_next(struct scatterlist * __kf_p0) {
    return (sg_next)(__kf_p0);
}

struct page * __kabi_wrap_camera_c0_sg_page(struct scatterlist * __kf_p0) {
    return (sg_page)(__kf_p0);
}

dma_addr_t __kabi_wrap_camera_c0_sg_phys(struct scatterlist * __kf_p0) {
    return (sg_phys)(__kf_p0);
}

void __kabi_wrap_camera_c0_sg_set_page(struct scatterlist * __kf_p0, struct page * __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (sg_set_page)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_camera_c0_t18_trace_cam_log_event(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, uint64_t __kf_p3) {
    (trace_cam_log_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU cam_smmu_api | 23 static-inline wrappers | 0 asm helpers | tracepoints=false */
