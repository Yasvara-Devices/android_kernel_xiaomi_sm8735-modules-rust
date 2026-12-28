/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c1::cam_sensor_spi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_io/cam_sensor_spi.h"

void * __kabi_wrap_camera_c1__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

uint16_t __kabi_wrap_camera_c1_cam_camera_spi_get_hlen(struct cam_camera_spi_inst * __kf_p0) {
    return (cam_camera_spi_get_hlen)(__kf_p0);
}

void __kabi_wrap_camera_c1_spi_message_add_tail(struct spi_transfer * __kf_p0, struct spi_message * __kf_p1) {
    (spi_message_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c1_spi_message_init(struct spi_message * __kf_p0) {
    (spi_message_init)(__kf_p0);
}

int __kabi_wrap_camera_c1_spi_write(struct spi_device * __kf_p0, const void * __kf_p1, size_t __kf_p2) {
    return (spi_write)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU cam_sensor_spi | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
