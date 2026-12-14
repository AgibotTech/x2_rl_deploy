#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to aimdk_msgs__msg__CommonRequest
/// 请求头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::RequestHeader,

}



impl Default for CommonRequest {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CommonRequest::default())
  }
}

impl rosidl_runtime_rs::Message for CommonRequest {
  type RmwMsg = super::msg::rmw::CommonRequest;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::RequestHeader::from_rmw_message(msg.header),
    }
  }
}


// Corresponds to aimdk_msgs__msg__CommonResponse
/// 响应头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::ResponseHeader,

    /// 响应状态码
    pub status: super::msg::CommonState,

    /// 响应消息
    pub message: std::string::String,

}



impl Default for CommonResponse {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CommonResponse::default())
  }
}

impl rosidl_runtime_rs::Message for CommonResponse {
  type RmwMsg = super::msg::rmw::CommonResponse;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        status: super::msg::CommonState::into_rmw_message(std::borrow::Cow::Owned(msg.status)).into_owned(),
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        status: super::msg::CommonState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.status)).into_owned(),
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::ResponseHeader::from_rmw_message(msg.header),
      status: super::msg::CommonState::from_rmw_message(msg.status),
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__CommonState

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CommonState::default())
  }
}

impl rosidl_runtime_rs::Message for CommonState {
  type RmwMsg = super::msg::rmw::CommonState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__CommonTaskResponse
/// 响应头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonTaskResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::ResponseHeader,

    /// 任务ID
    pub task_id: u64,

    /// 状态
    pub state: super::msg::CommonState,

}



impl Default for CommonTaskResponse {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CommonTaskResponse::default())
  }
}

impl rosidl_runtime_rs::Message for CommonTaskResponse {
  type RmwMsg = super::msg::rmw::CommonTaskResponse;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        task_id: msg.task_id,
        state: super::msg::CommonState::into_rmw_message(std::borrow::Cow::Owned(msg.state)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      task_id: msg.task_id,
        state: super::msg::CommonState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.state)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::ResponseHeader::from_rmw_message(msg.header),
      task_id: msg.task_id,
      state: super::msg::CommonState::from_rmw_message(msg.state),
    }
  }
}


// Corresponds to aimdk_msgs__msg__MessageHeader
/// World time stamp, which is expressed as seconds and nanoseconds.

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MessageHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::Time,

    /// Transform frame with which this data is associated.
    pub frame_id: std::string::String,

    /// Message's consecutively increasing ID
    pub sequence: u32,

    /// Time of receive data, Measurement time stamp, which is expressed as seconds and nanoseconds.
    pub meas_stamp: builtin_interfaces::msg::Time,

}



impl Default for MessageHeader {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::MessageHeader::default())
  }
}

impl rosidl_runtime_rs::Message for MessageHeader {
  type RmwMsg = super::msg::rmw::MessageHeader;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamp)).into_owned(),
        frame_id: msg.frame_id.as_str().into(),
        sequence: msg.sequence,
        meas_stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.meas_stamp)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamp)).into_owned(),
        frame_id: msg.frame_id.as_str().into(),
      sequence: msg.sequence,
        meas_stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.meas_stamp)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.stamp),
      frame_id: msg.frame_id.to_string(),
      sequence: msg.sequence,
      meas_stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.meas_stamp),
    }
  }
}


// Corresponds to aimdk_msgs__msg__RequestHeader
/// World time stamp, which is expressed as seconds and nanoseconds.

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RequestHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::Time,

}



impl Default for RequestHeader {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RequestHeader::default())
  }
}

impl rosidl_runtime_rs::Message for RequestHeader {
  type RmwMsg = super::msg::rmw::RequestHeader;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamp)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamp)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.stamp),
    }
  }
}


// Corresponds to aimdk_msgs__msg__ResponseHeader
/// World time stamp, which is expressed as seconds and nanoseconds.

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ResponseHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::Time,

    /// Return code, 0 for success, others for failure.
    pub code: i64,

}



impl Default for ResponseHeader {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ResponseHeader::default())
  }
}

impl rosidl_runtime_rs::Message for ResponseHeader {
  type RmwMsg = super::msg::rmw::ResponseHeader;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamp)).into_owned(),
        code: msg.code,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamp)).into_owned(),
      code: msg.code,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.stamp),
      code: msg.code,
    }
  }
}


// Corresponds to aimdk_msgs__msg__DomainErrorState

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::DomainErrorState::default())
  }
}

impl rosidl_runtime_rs::Message for DomainErrorState {
  type RmwMsg = super::msg::rmw::DomainErrorState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__JointCommand

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointCommand {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,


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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointCommand::default())
  }
}

impl rosidl_runtime_rs::Message for JointCommand {
  type RmwMsg = super::msg::rmw::JointCommand;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        position: msg.position,
        velocity: msg.velocity,
        effort: msg.effort,
        stiffness: msg.stiffness,
        damping: msg.damping,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      stiffness: msg.stiffness,
      damping: msg.damping,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      stiffness: msg.stiffness,
      damping: msg.damping,
    }
  }
}


// Corresponds to aimdk_msgs__msg__JointCommandArray

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointCommandArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joints: Vec<super::msg::JointCommand>,

}



impl Default for JointCommandArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointCommandArray::default())
  }
}

impl rosidl_runtime_rs::Message for JointCommandArray {
  type RmwMsg = super::msg::rmw::JointCommandArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        joints: msg.joints
          .into_iter()
          .map(|elem| super::msg::JointCommand::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        joints: msg.joints
          .iter()
          .map(|elem| super::msg::JointCommand::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      joints: msg.joints
          .into_iter()
          .map(super::msg::JointCommand::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__JointState

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,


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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointState::default())
  }
}

impl rosidl_runtime_rs::Message for JointState {
  type RmwMsg = super::msg::rmw::JointState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        position: msg.position,
        velocity: msg.velocity,
        effort: msg.effort,
        error_code: msg.error_code,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      error_code: msg.error_code,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      error_code: msg.error_code,
    }
  }
}


// Corresponds to aimdk_msgs__msg__JointStateArray

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointStateArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub state: super::msg::DomainErrorState,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joints: Vec<super::msg::JointState>,

}



impl Default for JointStateArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointStateArray::default())
  }
}

impl rosidl_runtime_rs::Message for JointStateArray {
  type RmwMsg = super::msg::rmw::JointStateArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        state: super::msg::DomainErrorState::into_rmw_message(std::borrow::Cow::Owned(msg.state)).into_owned(),
        joints: msg.joints
          .into_iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        state: super::msg::DomainErrorState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.state)).into_owned(),
        joints: msg.joints
          .iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      state: super::msg::DomainErrorState::from_rmw_message(msg.state),
      joints: msg.joints
          .into_iter()
          .map(super::msg::JointState::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__ModuleChannelInfo
/// 话题名

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModuleChannelInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,

    /// 类型名
    pub type_: std::string::String,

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
    pub backends: Vec<std::string::String>,

}



impl Default for ModuleChannelInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ModuleChannelInfo::default())
  }
}

impl rosidl_runtime_rs::Message for ModuleChannelInfo {
  type RmwMsg = super::msg::rmw::ModuleChannelInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        type_: msg.type_.as_str().into(),
        frequency: msg.frequency,
        min_time_diff: msg.min_time_diff,
        max_time_diff: msg.max_time_diff,
        std_dev: msg.std_dev,
        window_size: msg.window_size,
        timeout_threshold: msg.timeout_threshold,
        is_active: msg.is_active,
        is_timeout: msg.is_timeout,
        backends: msg.backends
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        type_: msg.type_.as_str().into(),
      frequency: msg.frequency,
      min_time_diff: msg.min_time_diff,
      max_time_diff: msg.max_time_diff,
      std_dev: msg.std_dev,
      window_size: msg.window_size,
      timeout_threshold: msg.timeout_threshold,
      is_active: msg.is_active,
      is_timeout: msg.is_timeout,
        backends: msg.backends
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      type_: msg.type_.to_string(),
      frequency: msg.frequency,
      min_time_diff: msg.min_time_diff,
      max_time_diff: msg.max_time_diff,
      std_dev: msg.std_dev,
      window_size: msg.window_size,
      timeout_threshold: msg.timeout_threshold,
      is_active: msg.is_active,
      is_timeout: msg.is_timeout,
      backends: msg.backends
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__ModuleResourceInfo

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModuleResourceInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub module_name: std::string::String,

    /// 模块rpc客户端信息
    pub rpc_clients: Vec<super::msg::ModuleRpcInfo>,

    /// 模块service channel信息
    pub rpc_services: Vec<super::msg::ModuleRpcInfo>,

    /// 模块pub channel信息
    pub pub_channels: Vec<super::msg::ModuleChannelInfo>,

    /// 模块sub channel信息
    pub sub_channels: Vec<super::msg::ModuleChannelInfo>,

}



impl Default for ModuleResourceInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ModuleResourceInfo::default())
  }
}

impl rosidl_runtime_rs::Message for ModuleResourceInfo {
  type RmwMsg = super::msg::rmw::ModuleResourceInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        module_name: msg.module_name.as_str().into(),
        rpc_clients: msg.rpc_clients
          .into_iter()
          .map(|elem| super::msg::ModuleRpcInfo::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        rpc_services: msg.rpc_services
          .into_iter()
          .map(|elem| super::msg::ModuleRpcInfo::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        pub_channels: msg.pub_channels
          .into_iter()
          .map(|elem| super::msg::ModuleChannelInfo::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        sub_channels: msg.sub_channels
          .into_iter()
          .map(|elem| super::msg::ModuleChannelInfo::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        module_name: msg.module_name.as_str().into(),
        rpc_clients: msg.rpc_clients
          .iter()
          .map(|elem| super::msg::ModuleRpcInfo::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        rpc_services: msg.rpc_services
          .iter()
          .map(|elem| super::msg::ModuleRpcInfo::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        pub_channels: msg.pub_channels
          .iter()
          .map(|elem| super::msg::ModuleChannelInfo::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        sub_channels: msg.sub_channels
          .iter()
          .map(|elem| super::msg::ModuleChannelInfo::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      module_name: msg.module_name.to_string(),
      rpc_clients: msg.rpc_clients
          .into_iter()
          .map(super::msg::ModuleRpcInfo::from_rmw_message)
          .collect(),
      rpc_services: msg.rpc_services
          .into_iter()
          .map(super::msg::ModuleRpcInfo::from_rmw_message)
          .collect(),
      pub_channels: msg.pub_channels
          .into_iter()
          .map(super::msg::ModuleChannelInfo::from_rmw_message)
          .collect(),
      sub_channels: msg.sub_channels
          .into_iter()
          .map(super::msg::ModuleChannelInfo::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__ModuleRpcInfo
/// 话题名

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModuleRpcInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,

    /// 类型名
    pub req_type: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub res_type: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub backends: Vec<std::string::String>,

}



impl Default for ModuleRpcInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ModuleRpcInfo::default())
  }
}

impl rosidl_runtime_rs::Message for ModuleRpcInfo {
  type RmwMsg = super::msg::rmw::ModuleRpcInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        req_type: msg.req_type.as_str().into(),
        res_type: msg.res_type.as_str().into(),
        backends: msg.backends
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        req_type: msg.req_type.as_str().into(),
        res_type: msg.res_type.as_str().into(),
        backends: msg.backends
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      req_type: msg.req_type.to_string(),
      res_type: msg.res_type.to_string(),
      backends: msg.backends
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__ProcessInfo
/// 消息头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ProcessInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,

    /// 程序名称
    pub app_name: std::string::String,

    /// 进程资源信息
    pub resource: super::msg::ProcessResourceInfo,


    // This member is not documented.
    #[allow(missing_docs)]
    pub modules: Vec<super::msg::ModuleResourceInfo>,

}



impl Default for ProcessInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ProcessInfo::default())
  }
}

impl rosidl_runtime_rs::Message for ProcessInfo {
  type RmwMsg = super::msg::rmw::ProcessInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        app_name: msg.app_name.as_str().into(),
        resource: super::msg::ProcessResourceInfo::into_rmw_message(std::borrow::Cow::Owned(msg.resource)).into_owned(),
        modules: msg.modules
          .into_iter()
          .map(|elem| super::msg::ModuleResourceInfo::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        app_name: msg.app_name.as_str().into(),
        resource: super::msg::ProcessResourceInfo::into_rmw_message(std::borrow::Cow::Borrowed(&msg.resource)).into_owned(),
        modules: msg.modules
          .iter()
          .map(|elem| super::msg::ModuleResourceInfo::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      app_name: msg.app_name.to_string(),
      resource: super::msg::ProcessResourceInfo::from_rmw_message(msg.resource),
      modules: msg.modules
          .into_iter()
          .map(super::msg::ModuleResourceInfo::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__ProcessResourceInfo
/// 进程ID

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ProcessResourceInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub process_id: u64,

    /// 进程名称
    pub process_name: std::string::String,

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
    pub threads: Vec<super::msg::ThreadResourceInfo>,

}



impl Default for ProcessResourceInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ProcessResourceInfo::default())
  }
}

impl rosidl_runtime_rs::Message for ProcessResourceInfo {
  type RmwMsg = super::msg::rmw::ProcessResourceInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        process_id: msg.process_id,
        process_name: msg.process_name.as_str().into(),
        process_mem_usage: msg.process_mem_usage,
        process_mem_usage_ratio: msg.process_mem_usage_ratio,
        process_cpu_usage_ratio: msg.process_cpu_usage_ratio,
        thread_count: msg.thread_count,
        threads: msg.threads
          .into_iter()
          .map(|elem| super::msg::ThreadResourceInfo::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      process_id: msg.process_id,
        process_name: msg.process_name.as_str().into(),
      process_mem_usage: msg.process_mem_usage,
      process_mem_usage_ratio: msg.process_mem_usage_ratio,
      process_cpu_usage_ratio: msg.process_cpu_usage_ratio,
      thread_count: msg.thread_count,
        threads: msg.threads
          .iter()
          .map(|elem| super::msg::ThreadResourceInfo::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      process_id: msg.process_id,
      process_name: msg.process_name.to_string(),
      process_mem_usage: msg.process_mem_usage,
      process_mem_usage_ratio: msg.process_mem_usage_ratio,
      process_cpu_usage_ratio: msg.process_cpu_usage_ratio,
      thread_count: msg.thread_count,
      threads: msg.threads
          .into_iter()
          .map(super::msg::ThreadResourceInfo::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__ThreadResourceInfo
/// 线程ID

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ThreadResourceInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub thread_id: u64,

    /// 线程名称
    pub thread_name: std::string::String,

    /// 当前线程cpu使用率
    pub cpu_usage_ratio: f64,

    /// 当前进程调度策略
    pub cpu_sched_policy: std::string::String,

    /// 当前进程调度优先级
    pub cpu_sched_priority: i32,

    /// 当前进程绑定cpu
    pub bounding_cpus: Vec<i32>,

}



impl Default for ThreadResourceInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ThreadResourceInfo::default())
  }
}

impl rosidl_runtime_rs::Message for ThreadResourceInfo {
  type RmwMsg = super::msg::rmw::ThreadResourceInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        thread_id: msg.thread_id,
        thread_name: msg.thread_name.as_str().into(),
        cpu_usage_ratio: msg.cpu_usage_ratio,
        cpu_sched_policy: msg.cpu_sched_policy.as_str().into(),
        cpu_sched_priority: msg.cpu_sched_priority,
        bounding_cpus: msg.bounding_cpus.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      thread_id: msg.thread_id,
        thread_name: msg.thread_name.as_str().into(),
      cpu_usage_ratio: msg.cpu_usage_ratio,
        cpu_sched_policy: msg.cpu_sched_policy.as_str().into(),
      cpu_sched_priority: msg.cpu_sched_priority,
        bounding_cpus: msg.bounding_cpus.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      thread_id: msg.thread_id,
      thread_name: msg.thread_name.to_string(),
      cpu_usage_ratio: msg.cpu_usage_ratio,
      cpu_sched_policy: msg.cpu_sched_policy.to_string(),
      cpu_sched_priority: msg.cpu_sched_priority,
      bounding_cpus: msg.bounding_cpus
          .into_iter()
          .collect(),
    }
  }
}


