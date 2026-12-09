package main

import (
 "time"
 pb "github.com/luwenzhen/token-bus-robot-stack/cloud_gateway/proto"
)

type RobotSession struct {
 sn uint32
 lastSeen time.Time
 isOnline bool
 telemetryLog []*pb.RobotTelemetry
}

func NewRobotSession(sn uint32) *RobotSession {
 return &RobotSession{
  sn: sn,
  isOnline: true,
  lastSeen: time.Now(),
 }
}

func (s *RobotSession) Append(tel *pb.RobotTelemetry) {
 s.lastSeen = time.Now()
 s.telemetryLog = append(s.telemetryLog, tel)
 if len(s.telemetryLog) > 100 {
  s.telemetryLog = s.telemetryLog[1:]
 }
}

func (s *RobotSession) MarkOffline() {
 s.isOnline = false
}
