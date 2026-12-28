/*
 * A test fault, never part of a system: a platform device whose .shutdown, when
 * armed, never returns, so device_shutdown() hangs as walleye's ipa_remove() did.
 * It shows whether a bound on the shutdown ends such a hang.
 */
#define pr_fmt(fmt) KBUILD_MODNAME ": " fmt

#include <linux/delay.h>
#include <linux/module.h>
#include <linux/platform_device.h>

static bool armed;
module_param(armed, bool, 0644);
MODULE_PARM_DESC(armed, "make .shutdown never return (default: it returns at once)");

static void hang_shutdown(struct platform_device *pdev)
{
	unsigned int s = 0;

	if (!armed) {
		pr_emerg("shutdown entered, not armed, returning\n");
		return;
	}
	pr_emerg("shutdown entered, never returning\n");
	for (;;) {
		msleep(1000);
		if (++s % 5 == 0)
			pr_emerg("still in shutdown after %u s\n", s);
	}
}

static struct platform_driver hang_driver = {
	.driver.name = KBUILD_MODNAME,
	.shutdown = hang_shutdown,
};

static struct platform_device *hang_device;

static int __init hang_init(void)
{
	int err = platform_driver_register(&hang_driver);

	if (err)
		return err;
	hang_device = platform_device_register_simple(KBUILD_MODNAME, PLATFORM_DEVID_NONE, NULL, 0);
	if (IS_ERR(hang_device)) {
		err = PTR_ERR(hang_device);
		goto unregister_driver;
	}
	/* An unbound device's .shutdown is never called: the test would pass for nothing. */
	if (!device_is_bound(&hang_device->dev)) {
		err = -ENODEV;
		goto unregister_device;
	}
	pr_info("loaded, armed=%d\n", armed);
	return 0;

unregister_device:
	platform_device_unregister(hang_device);
unregister_driver:
	platform_driver_unregister(&hang_driver);
	return err;
}

static void __exit hang_exit(void)
{
	platform_device_unregister(hang_device);
	platform_driver_unregister(&hang_driver);
}

module_init(hang_init);
module_exit(hang_exit);

MODULE_DESCRIPTION("Test fault: a device shutdown that never returns");
MODULE_LICENSE("GPL");
