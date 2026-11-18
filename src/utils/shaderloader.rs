use glow::HasContext;

pub struct ShaderLoader;

impl ShaderLoader {
    pub fn create_shader_program(
        gl: &glow::Context,
        vertex_file_path: &str,
        fragment_file_path: &str,
    ) -> Result<glow::Program, String> {
        // Create and compile the shaders.
        let vertex_shader_id = Self::create_shader(gl, glow::VERTEX_SHADER, vertex_file_path)?;
        let fragment_shader_id =
            Self::create_shader(gl, glow::FRAGMENT_SHADER, fragment_file_path)?;

        // Link the shader program.
        let program_id = unsafe { gl.create_program() }.map_err(|e| e.to_string())?;
        unsafe {
            gl.attach_shader(program_id, vertex_shader_id);
            gl.attach_shader(program_id, fragment_shader_id);
            gl.link_program(program_id);

            // Print the info log if error
            if !gl.get_program_link_status(program_id) {
                let log = gl.get_program_info_log(program_id);
                gl.delete_program(program_id);
                return Err(log);
            }

            // Shaders no longer necessary, stored in program
            gl.delete_shader(vertex_shader_id);
            gl.delete_shader(fragment_shader_id);
        }

        Ok(program_id)
    }

    fn create_shader(
        gl: &glow::Context,
        shader_type: u32,
        filepath: &str,
    ) -> Result<glow::Shader, String> {
        let shader_id = unsafe { gl.create_shader(shader_type) }.map_err(|e| e.to_string())?;

        // Read shader file.
        let code = std::fs::read_to_string(filepath)
            .map_err(|_| format!("Failed to open shader: {}", filepath))?;

        unsafe {
            // Compile shader code.
            gl.shader_source(shader_id, &code);
            gl.compile_shader(shader_id);

            // Print info log if shader fails to compile.
            if !gl.get_shader_compile_status(shader_id) {
                let log = gl.get_shader_info_log(shader_id);
                gl.delete_shader(shader_id);
                return Err(log);
            }
        }

        Ok(shader_id)
    }
}
