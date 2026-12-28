/* Auto-generated per-TU Layer-2 Kernel ABI C glue: btfmcodec::btfm_codec_interface */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc/qcom_rproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/bt-kernel/btfmcodec/include/btfm_codec.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/bt-kernel/btfmcodec/include/btfm_codec_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/bt-kernel/btfmcodec/include/btfm_codec_pkt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/bt-kernel/btfmcodec/include/btfm_codec_btadv_interface.h"

void __kabi_wrap_btfmcodec_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_btfmcodec_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_btfmcodec_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_btfmcodec_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

unsigned int __kabi_wrap_btfmcodec_params_channels(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_channels)(__kf_p0);
}

unsigned int __kabi_wrap_btfmcodec_params_rate(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_rate)(__kf_p0);
}

int __kabi_wrap_btfmcodec_params_width(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_width)(__kf_p0);
}

void * __kabi_wrap_btfmcodec_snd_soc_component_get_drvdata(struct snd_soc_component * __kf_p0) {
    return (snd_soc_component_get_drvdata)(__kf_p0);
}

/* TU btfm_codec_interface | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
