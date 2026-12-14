// SPDX-License-Identifier: GPL-2.0

#include "asm-generic/errno-base.h"
#include <linux/acpi.h>
#include <linux/module.h>
#include <linux/wmi.h>

#define NAME "fanspeed"

/////////////////////
/// WMI INTERFACE ///
/////////////////////

#define GUID "7A4DDFE7-5B5D-40B4-8595-4408E0CC7F56"
typedef enum : u32 { FanMode = 14, FanSpeed = 16 } Method;
typedef enum : u64 { Auto = 0x10001, Turbo = 0x20001, Manual = 0x30001 } Speed;

static int wmi(Method method, Speed value) {
        struct acpi_buffer in = {sizeof(value), &value};
        struct acpi_buffer res = {ACPI_ALLOCATE_BUFFER, NULL};
        const union acpi_object *obj;
        u64 out = 0;

        if (ACPI_FAILURE(wmi_evaluate_method(GUID, 0, method, &in, &res))) return -EIO;
        obj = res.pointer;
        if (!obj) return -EIO;
        if (obj->type == ACPI_TYPE_INTEGER)
                out = obj->integer.value;
        else if (obj->type == ACPI_TYPE_BUFFER)
                memcpy(&out, obj->buffer.pointer, min_t(u32, obj->buffer.length, 8));
        kfree(obj);

        pr_info(NAME ": method %u value 0x%llx -> 0x%llx\n", method, value, out);
        return (out & 0xff) ? -EIO : 0;
}

//////////////////////
/// USER INTERFACE ///
//////////////////////

static int level = Auto;

static int set(const char *val, const struct kernel_param *kp) {
        int n;
        int ret = kstrtoint(val, 10, &n);

        if (ret) return ret;
        if (n < -1 || n > 4) return -EINVAL;

        if (n == -1)
                ret = wmi(FanMode, Auto);
        else if (n == 4)
                ret = wmi(FanMode, Turbo);
        else {
                ret = wmi(FanMode, Manual);
                if (ret) return ret;
                int speed_percentage = n * 25;
                ret = wmi(FanSpeed, (speed_percentage << 8) | 1);
        }
        if (!ret) level = n;
        return ret;
}

////////////////////////
/// KERNEL INTERFACE ///
////////////////////////

static const struct kernel_param_ops max_ops = {
    .set = set,
    .get = param_get_int,
};
module_param_cb(max, &max_ops, &level, 0644);
MODULE_PARM_DESC(max, "-1 auto, 0 off, 1-3 increasing speed, 4 turbo");

static int __init modinit(void) {
        return wmi_has_guid(GUID) ? 0 : -EPERM;
}

static void __exit modexit(void) {
        if (level != -1) wmi(FanMode, Auto);
}

module_init(modinit);
module_exit(modexit);
MODULE_DESCRIPTION("Acer fan speed control");
MODULE_LICENSE("GPL");
