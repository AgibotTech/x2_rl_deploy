#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonRequest() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CommonRequest__init(msg: *mut CommonRequest) -> bool;
    fn aimdk_msgs__msg__CommonRequest__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CommonRequest>, size: usize) -> bool;
    fn aimdk_msgs__msg__CommonRequest__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CommonRequest>);
    fn aimdk_msgs__msg__CommonRequest__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CommonRequest>, out_seq: *mut rosidl_runtime_rs::Sequence<CommonRequest>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CommonRequest
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 请求头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::RequestHeader,

}



impl Default for CommonRequest {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CommonRequest__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CommonRequest__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CommonRequest {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonRequest__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonRequest__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonRequest__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CommonRequest {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CommonRequest where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CommonRequest";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonRequest() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonResponse() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CommonResponse__init(msg: *mut CommonResponse) -> bool;
    fn aimdk_msgs__msg__CommonResponse__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CommonResponse>, size: usize) -> bool;
    fn aimdk_msgs__msg__CommonResponse__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CommonResponse>);
    fn aimdk_msgs__msg__CommonResponse__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CommonResponse>, out_seq: *mut rosidl_runtime_rs::Sequence<CommonResponse>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CommonResponse
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 响应头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::ResponseHeader,

    /// 响应状态码
    pub status: super::super::msg::rmw::CommonState,

    /// 响应消息
    pub message: rosidl_runtime_rs::String,

}



impl Default for CommonResponse {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CommonResponse__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CommonResponse__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CommonResponse {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonResponse__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonResponse__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonResponse__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CommonResponse {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CommonResponse where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CommonResponse";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonResponse() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CommonState__init(msg: *mut CommonState) -> bool;
    fn aimdk_msgs__msg__CommonState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CommonState>, size: usize) -> bool;
    fn aimdk_msgs__msg__CommonState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CommonState>);
    fn aimdk_msgs__msg__CommonState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CommonState>, out_seq: *mut rosidl_runtime_rs::Sequence<CommonState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CommonState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl CommonState {
    /// 未知
    pub const UNKNOWN: i32 = 0;

    /// 成功
    pub const SUCCESS: i32 = 1;

    /// 失败
    pub const FAILURE: i32 = 2;

    /// 中止
    pub const ABORTED: i32 = 3;

    /// 超时
    pub const TIMEOUT: i32 = 4;

    /// 无效
    pub const INVALID: i32 = 5;

    /// 手动
    pub const IN_MANUAL: i32 = 6;

    /// 未就绪
    pub const NOT_READY: i32 = 100;

    /// 等待中
    pub const PENDING: i32 = 200;

    /// 已创建
    pub const CREATED: i32 = 300;

    /// 运行中
    pub const RUNNING: i32 = 400;

}


impl Default for CommonState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CommonState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CommonState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CommonState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CommonState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CommonState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CommonState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonTaskResponse() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CommonTaskResponse__init(msg: *mut CommonTaskResponse) -> bool;
    fn aimdk_msgs__msg__CommonTaskResponse__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CommonTaskResponse>, size: usize) -> bool;
    fn aimdk_msgs__msg__CommonTaskResponse__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CommonTaskResponse>);
    fn aimdk_msgs__msg__CommonTaskResponse__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CommonTaskResponse>, out_seq: *mut rosidl_runtime_rs::Sequence<CommonTaskResponse>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CommonTaskResponse
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 响应头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonTaskResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::ResponseHeader,

    /// 任务ID
    pub task_id: u64,

    /// 状态
    pub state: super::super::msg::rmw::CommonState,

}



impl Default for CommonTaskResponse {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CommonTaskResponse__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CommonTaskResponse__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CommonTaskResponse {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonTaskResponse__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonTaskResponse__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonTaskResponse__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CommonTaskResponse {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CommonTaskResponse where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CommonTaskResponse";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonTaskResponse() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__MessageHeader() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__MessageHeader__init(msg: *mut MessageHeader) -> bool;
    fn aimdk_msgs__msg__MessageHeader__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MessageHeader>, size: usize) -> bool;
    fn aimdk_msgs__msg__MessageHeader__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MessageHeader>);
    fn aimdk_msgs__msg__MessageHeader__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MessageHeader>, out_seq: *mut rosidl_runtime_rs::Sequence<MessageHeader>) -> bool;
}

// Corresponds to aimdk_msgs__msg__MessageHeader
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// World time stamp, which is expressed as seconds and nanoseconds.

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MessageHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

    /// Transform frame with which this data is associated.
    pub frame_id: rosidl_runtime_rs::String,

    /// Message's consecutively increasing ID
    pub sequence: u32,

    /// Time of receive data, Measurement time stamp, which is expressed as seconds and nanoseconds.
    pub meas_stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for MessageHeader {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__MessageHeader__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__MessageHeader__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MessageHeader {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__MessageHeader__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__MessageHeader__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__MessageHeader__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MessageHeader {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MessageHeader where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/MessageHeader";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__MessageHeader() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__RequestHeader() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__RequestHeader__init(msg: *mut RequestHeader) -> bool;
    fn aimdk_msgs__msg__RequestHeader__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RequestHeader>, size: usize) -> bool;
    fn aimdk_msgs__msg__RequestHeader__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RequestHeader>);
    fn aimdk_msgs__msg__RequestHeader__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RequestHeader>, out_seq: *mut rosidl_runtime_rs::Sequence<RequestHeader>) -> bool;
}

// Corresponds to aimdk_msgs__msg__RequestHeader
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// World time stamp, which is expressed as seconds and nanoseconds.

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RequestHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for RequestHeader {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__RequestHeader__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__RequestHeader__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RequestHeader {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__RequestHeader__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__RequestHeader__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__RequestHeader__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RequestHeader {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RequestHeader where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/RequestHeader";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__RequestHeader() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ResponseHeader() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__ResponseHeader__init(msg: *mut ResponseHeader) -> bool;
    fn aimdk_msgs__msg__ResponseHeader__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ResponseHeader>, size: usize) -> bool;
    fn aimdk_msgs__msg__ResponseHeader__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ResponseHeader>);
    fn aimdk_msgs__msg__ResponseHeader__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ResponseHeader>, out_seq: *mut rosidl_runtime_rs::Sequence<ResponseHeader>) -> bool;
}

// Corresponds to aimdk_msgs__msg__ResponseHeader
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// World time stamp, which is expressed as seconds and nanoseconds.

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ResponseHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

    /// Return code, 0 for success, others for failure.
    pub code: i64,

}



impl Default for ResponseHeader {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__ResponseHeader__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__ResponseHeader__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ResponseHeader {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ResponseHeader__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ResponseHeader__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ResponseHeader__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ResponseHeader {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ResponseHeader where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/ResponseHeader";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ResponseHeader() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DomainErrorState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__DomainErrorState__init(msg: *mut DomainErrorState) -> bool;
    fn aimdk_msgs__msg__DomainErrorState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DomainErrorState>, size: usize) -> bool;
    fn aimdk_msgs__msg__DomainErrorState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DomainErrorState>);
    fn aimdk_msgs__msg__DomainErrorState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DomainErrorState>, out_seq: *mut rosidl_runtime_rs::Sequence<DomainErrorState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__DomainErrorState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DomainErrorState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: u8,

}

impl DomainErrorState {
    /// 0: 无状态, 1: 阻尼模式, 2: 下电模式, 3: 下使能模式, 4: CAN通信断连模式, 其他：等同于无状态
    /// 无状态
    pub const NONE: u8 = 0;

    /// 阻尼模式
    pub const DAMPING: u8 = 1;

    /// 下电模式
    pub const POWERDOWN: u8 = 2;

    /// 下使能模式
    pub const DISABLE: u8 = 3;

    /// 通信断连模式
    pub const DISCONNECT: u8 = 4;

}


impl Default for DomainErrorState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__DomainErrorState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__DomainErrorState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DomainErrorState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DomainErrorState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DomainErrorState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DomainErrorState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DomainErrorState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DomainErrorState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/DomainErrorState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DomainErrorState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointCommand() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__JointCommand__init(msg: *mut JointCommand) -> bool;
    fn aimdk_msgs__msg__JointCommand__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointCommand>, size: usize) -> bool;
    fn aimdk_msgs__msg__JointCommand__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointCommand>);
    fn aimdk_msgs__msg__JointCommand__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointCommand>, out_seq: *mut rosidl_runtime_rs::Sequence<JointCommand>) -> bool;
}

// Corresponds to aimdk_msgs__msg__JointCommand
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointCommand {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub position: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub velocity: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub effort: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stiffness: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub damping: f64,

}



impl Default for JointCommand {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__JointCommand__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__JointCommand__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointCommand {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommand__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommand__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommand__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointCommand {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointCommand where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/JointCommand";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointCommand() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointCommandArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__JointCommandArray__init(msg: *mut JointCommandArray) -> bool;
    fn aimdk_msgs__msg__JointCommandArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointCommandArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__JointCommandArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointCommandArray>);
    fn aimdk_msgs__msg__JointCommandArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointCommandArray>, out_seq: *mut rosidl_runtime_rs::Sequence<JointCommandArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__JointCommandArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointCommandArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joints: rosidl_runtime_rs::Sequence<super::super::msg::rmw::JointCommand>,

}



impl Default for JointCommandArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__JointCommandArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__JointCommandArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointCommandArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommandArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommandArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommandArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointCommandArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointCommandArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/JointCommandArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointCommandArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__JointState__init(msg: *mut JointState) -> bool;
    fn aimdk_msgs__msg__JointState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointState>, size: usize) -> bool;
    fn aimdk_msgs__msg__JointState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointState>);
    fn aimdk_msgs__msg__JointState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointState>, out_seq: *mut rosidl_runtime_rs::Sequence<JointState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__JointState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub position: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub velocity: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub effort: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub error_code: u16,

}



impl Default for JointState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__JointState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__JointState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/JointState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointStateArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__JointStateArray__init(msg: *mut JointStateArray) -> bool;
    fn aimdk_msgs__msg__JointStateArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointStateArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__JointStateArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointStateArray>);
    fn aimdk_msgs__msg__JointStateArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointStateArray>, out_seq: *mut rosidl_runtime_rs::Sequence<JointStateArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__JointStateArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointStateArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub state: super::super::msg::rmw::DomainErrorState,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joints: rosidl_runtime_rs::Sequence<super::super::msg::rmw::JointState>,

}



impl Default for JointStateArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__JointStateArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__JointStateArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointStateArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointStateArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointStateArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointStateArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointStateArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointStateArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/JointStateArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointStateArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ModuleChannelInfo() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__ModuleChannelInfo__init(msg: *mut ModuleChannelInfo) -> bool;
    fn aimdk_msgs__msg__ModuleChannelInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModuleChannelInfo>, size: usize) -> bool;
    fn aimdk_msgs__msg__ModuleChannelInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModuleChannelInfo>);
    fn aimdk_msgs__msg__ModuleChannelInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModuleChannelInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<ModuleChannelInfo>) -> bool;
}

// Corresponds to aimdk_msgs__msg__ModuleChannelInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 话题名

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModuleChannelInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,

    /// 类型名
    pub type_: rosidl_runtime_rs::String,

    /// 当前频率（Hz）
    pub frequency: f64,

    /// 最小时间差(s)
    pub min_time_diff: f64,

    /// 最大时间差(s)
    pub max_time_diff: f64,

    /// 标准差(s)
    pub std_dev: f64,

    /// 统计滑动窗口大小(ms)
    pub window_size: i32,

    /// 超时阈值(s)
    pub timeout_threshold: f64,

    /// 是否活跃(只要收到过一帧消息，则置为true，未收到则为false)
    pub is_active: bool,

    /// 当前状态是否超时
    pub is_timeout: bool,

    /// 通讯后端
    pub backends: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

}



impl Default for ModuleChannelInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__ModuleChannelInfo__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__ModuleChannelInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModuleChannelInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ModuleChannelInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ModuleChannelInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ModuleChannelInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModuleChannelInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModuleChannelInfo where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/ModuleChannelInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ModuleChannelInfo() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ModuleResourceInfo() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__ModuleResourceInfo__init(msg: *mut ModuleResourceInfo) -> bool;
    fn aimdk_msgs__msg__ModuleResourceInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModuleResourceInfo>, size: usize) -> bool;
    fn aimdk_msgs__msg__ModuleResourceInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModuleResourceInfo>);
    fn aimdk_msgs__msg__ModuleResourceInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModuleResourceInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<ModuleResourceInfo>) -> bool;
}

// Corresponds to aimdk_msgs__msg__ModuleResourceInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModuleResourceInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub module_name: rosidl_runtime_rs::String,

    /// 模块rpc客户端信息
    pub rpc_clients: rosidl_runtime_rs::Sequence<super::super::msg::rmw::ModuleRpcInfo>,

    /// 模块service channel信息
    pub rpc_services: rosidl_runtime_rs::Sequence<super::super::msg::rmw::ModuleRpcInfo>,

    /// 模块pub channel信息
    pub pub_channels: rosidl_runtime_rs::Sequence<super::super::msg::rmw::ModuleChannelInfo>,

    /// 模块sub channel信息
    pub sub_channels: rosidl_runtime_rs::Sequence<super::super::msg::rmw::ModuleChannelInfo>,

}



impl Default for ModuleResourceInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__ModuleResourceInfo__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__ModuleResourceInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModuleResourceInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ModuleResourceInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ModuleResourceInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ModuleResourceInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModuleResourceInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModuleResourceInfo where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/ModuleResourceInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ModuleResourceInfo() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ModuleRpcInfo() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__ModuleRpcInfo__init(msg: *mut ModuleRpcInfo) -> bool;
    fn aimdk_msgs__msg__ModuleRpcInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModuleRpcInfo>, size: usize) -> bool;
    fn aimdk_msgs__msg__ModuleRpcInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModuleRpcInfo>);
    fn aimdk_msgs__msg__ModuleRpcInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModuleRpcInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<ModuleRpcInfo>) -> bool;
}

// Corresponds to aimdk_msgs__msg__ModuleRpcInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 话题名

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModuleRpcInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,

    /// 类型名
    pub req_type: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub res_type: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub backends: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

}



impl Default for ModuleRpcInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__ModuleRpcInfo__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__ModuleRpcInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModuleRpcInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ModuleRpcInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ModuleRpcInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ModuleRpcInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModuleRpcInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModuleRpcInfo where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/ModuleRpcInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ModuleRpcInfo() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ProcessInfo() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__ProcessInfo__init(msg: *mut ProcessInfo) -> bool;
    fn aimdk_msgs__msg__ProcessInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ProcessInfo>, size: usize) -> bool;
    fn aimdk_msgs__msg__ProcessInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ProcessInfo>);
    fn aimdk_msgs__msg__ProcessInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ProcessInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<ProcessInfo>) -> bool;
}

// Corresponds to aimdk_msgs__msg__ProcessInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 消息头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ProcessInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,

    /// 程序名称
    pub app_name: rosidl_runtime_rs::String,

    /// 进程资源信息
    pub resource: super::super::msg::rmw::ProcessResourceInfo,


    // This member is not documented.
    #[allow(missing_docs)]
    pub modules: rosidl_runtime_rs::Sequence<super::super::msg::rmw::ModuleResourceInfo>,

}



impl Default for ProcessInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__ProcessInfo__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__ProcessInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ProcessInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ProcessInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ProcessInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ProcessInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ProcessInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ProcessInfo where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/ProcessInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ProcessInfo() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ProcessResourceInfo() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__ProcessResourceInfo__init(msg: *mut ProcessResourceInfo) -> bool;
    fn aimdk_msgs__msg__ProcessResourceInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ProcessResourceInfo>, size: usize) -> bool;
    fn aimdk_msgs__msg__ProcessResourceInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ProcessResourceInfo>);
    fn aimdk_msgs__msg__ProcessResourceInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ProcessResourceInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<ProcessResourceInfo>) -> bool;
}

// Corresponds to aimdk_msgs__msg__ProcessResourceInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 进程ID

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ProcessResourceInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub process_id: u64,

    /// 进程名称
    pub process_name: rosidl_runtime_rs::String,

    /// 当前进程内存使用量(kb)
    pub process_mem_usage: u64,

    /// 当前进程内存使用率
    pub process_mem_usage_ratio: f64,

    /// 当前进程cpu使用率
    pub process_cpu_usage_ratio: f64,

    /// 当前进程线程数
    pub thread_count: u64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub threads: rosidl_runtime_rs::Sequence<super::super::msg::rmw::ThreadResourceInfo>,

}



impl Default for ProcessResourceInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__ProcessResourceInfo__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__ProcessResourceInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ProcessResourceInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ProcessResourceInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ProcessResourceInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ProcessResourceInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ProcessResourceInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ProcessResourceInfo where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/ProcessResourceInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ProcessResourceInfo() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ThreadResourceInfo() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__ThreadResourceInfo__init(msg: *mut ThreadResourceInfo) -> bool;
    fn aimdk_msgs__msg__ThreadResourceInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ThreadResourceInfo>, size: usize) -> bool;
    fn aimdk_msgs__msg__ThreadResourceInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ThreadResourceInfo>);
    fn aimdk_msgs__msg__ThreadResourceInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ThreadResourceInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<ThreadResourceInfo>) -> bool;
}

// Corresponds to aimdk_msgs__msg__ThreadResourceInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 线程ID

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ThreadResourceInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub thread_id: u64,

    /// 线程名称
    pub thread_name: rosidl_runtime_rs::String,

    /// 当前线程cpu使用率
    pub cpu_usage_ratio: f64,

    /// 当前进程调度策略
    pub cpu_sched_policy: rosidl_runtime_rs::String,

    /// 当前进程调度优先级
    pub cpu_sched_priority: i32,

    /// 当前进程绑定cpu
    pub bounding_cpus: rosidl_runtime_rs::Sequence<i32>,

}



impl Default for ThreadResourceInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__ThreadResourceInfo__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__ThreadResourceInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ThreadResourceInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ThreadResourceInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ThreadResourceInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ThreadResourceInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ThreadResourceInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ThreadResourceInfo where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/ThreadResourceInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ThreadResourceInfo() }
  }
}


