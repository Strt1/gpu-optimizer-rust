LOCAL_PATH := $(call my-dir)
include $(CLEAR_VARS)
LOCAL_MODULE    := gpu_optimizer_rust
LOCAL_SRC_FILES := core-rust/src/lib.rs
LOCAL_SHARED_LIBRARIES := log
include $(BUILD_SHARED_LIBRARY)
