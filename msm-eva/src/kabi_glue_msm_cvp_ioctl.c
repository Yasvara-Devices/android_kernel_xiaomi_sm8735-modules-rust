/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_eva::msm_cvp_ioctl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_private.h"

void * __kabi_wrap_msm_eva___uaccess_mask_ptr(const void * __kf_p0) {
    return (__uaccess_mask_ptr)(__kf_p0);
}

int __kabi_wrap_msm_eva_access_ok(const void * __kf_p0, unsigned long __kf_p1) {
    return (access_ok)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_msm_eva_compat_ptr(compat_uptr_t __kf_p0) {
    return (compat_ptr)(__kf_p0);
}

void __kabi_wrap_msm_eva_might_fault(void) {
    (might_fault)();
}

bool __kabi_wrap_msm_eva_uaccess_ttbr0_disable(void) {
    return (uaccess_ttbr0_disable)();
}

bool __kabi_wrap_msm_eva_uaccess_ttbr0_enable(void) {
    return (uaccess_ttbr0_enable)();
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_2(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_3(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_4(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_5(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_6(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_7(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%x0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_8(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_9(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%x0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_10(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_11(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%x0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_12(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_13(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_14(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%x0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_15(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_16(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_17(void * __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%x0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_18(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_19(void * __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%x0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_20(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_21(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_22(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_23(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_24(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_25(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_26(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_27(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_28(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_29(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_30(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_31(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_32(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_33(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_34(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_35(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_36(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_37(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_38(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_39(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_40(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_41(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_42(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_43(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_44(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_45(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_46(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_47(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_48(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_49(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_50(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_51(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_52(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_53(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_54(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_55(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_56(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_57(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_58(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_59(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_60(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_61(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_62(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_63(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_64(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_65(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_66(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_67(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_68(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_69(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

int __kabi_asm_goto_msm_eva_msm_cvp_ioctl_70(unsigned int __kf_in0, void * __kf_in1) {
    __asm__ volatile goto("1:\tsttr\t%w0, [%1]\n2:\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" :  : "rZ"(__kf_in0), "r"(__kf_in1) :  : __kf_lbl0);
    return 0;
__kf_lbl0:
    return 1;
}

/* TU msm_cvp_ioctl | 6 static-inline wrappers | 69 asm helpers | tracepoints=false */
