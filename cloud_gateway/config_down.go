package main

import (
 "net/http"
 "google.golang.org/protobuf/proto"
 pb "github.com/luwenzhen/token-bus-robot-stack/cloud_gateway/proto"
)

func serveConfigDown(w http.ResponseWriter, r *http.Request) {
 resp := &pb.CloudConfigDown{
  HylScriptBin: []byte{},
  Checksum: 0,
 }
 data, err := proto.Marshal(resp)
 if err != nil {
  w.WriteHeader(http.StatusInternalServerError)
  return
 }
 _, _ = w.Write(data)
}
