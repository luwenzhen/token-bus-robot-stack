fn main() -> Result<(), Box<dyn std::error::Error>> {
    prost_build::compile_protos(&["src/proto/robot_bridge.proto"], &["src/proto/"])?;
    Ok(())
}
