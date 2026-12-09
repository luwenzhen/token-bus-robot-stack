package main

import (
 "sync"
 pb "github.com/luwenzhen/token-bus-robot-stack/cloud_gateway/proto"
)

type RobotHub struct {
 mu sync.Mutex
 robotMap map[uint32]*RobotSession
}

func NewRobotHub() *RobotHub {
 return &RobotHub{
  robotMap: make(map[uint32]*RobotSession),
 }
}

func (h *RobotHub) AcceptTelemetry(tel *pb.RobotTelemetry) {
 h.mu.Lock()
 defer h.mu.Unlock()
 sn := tel.RobotSn
 sess, ok := h.robotMap[sn]
 if !ok {
  sess = NewRobotSession(sn)
  h.robotMap[sn] = sess
 }
 sess.Append(tel)
 if !tel.HardwareOnlineEnable {
  sess.MarkOffline()
 }
}
