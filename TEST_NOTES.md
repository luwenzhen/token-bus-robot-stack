# 测试用例文档 token-bus-robot-stack

## 安全测试
1. 硬件拨码切离线：Rust云桥必须拒绝所有上报，Go网关收不到任何数据包
2. 篡改下发汇原脚本：Rust VM校验checksum失败，拒绝加载脚本

## 总线压力测试
- 多节点并发 BUS_CALL，验证优先级排队
- HOLD阻塞等待事件，RELEASE后调度下一个最高优先级节点
- 统计时延直方图，观测总线延迟分布

## 编译环境
- C/ASM：arm-linux-gnueabihf-gcc 交叉编译器
- Rust：rustup target add armv7-unknown-linux-gnueabihf
- Go：go 1.22+

## 风险清单
1. 汇编总线原子代码禁止修改，修改会引发令牌竞争、总线卡死
2. Go网关不能下发直接控制伺服的指令，仅下发编排脚本模板
3. 实时闭环始终在板载C层，云端不参与运动控制
