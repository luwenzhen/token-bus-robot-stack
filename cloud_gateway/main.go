package main

import (
 "net"
 "net/http"
 "google.golang.org/protobuf/proto"
 pb "github.com/luwenzhen/token-bus-robot-stack/cloud_gateway/proto"
)

func main() {
 hub := NewRobotHub()
 http.HandleFunc("/config-down", serveConfigDown)
 listener, err := net.Listen("tcp", ":9000")
 if err != nil {
  panic(err)
 }
 println("gateway listen :9000")
 for {
  conn, err := listener.Accept()
  if err != nil {
   continue
  }
  go func(c net.Conn) {
   defer c.Close()
   buf := make([]byte, 1024)
   n, err := c.Read(buf)
   if err != nil {
    return
   }
   var tel pb.RobotTelemetry
   if err := proto.Unmarshal(buf[:n], &tel); err == nil {
    hub.AcceptTelemetry(&tel)
   }
  }(conn)
 }
}
