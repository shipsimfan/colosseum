use crate::{Logger, file_io::ReadImageFileOp};
use colosseum_core::{debug, new_error, warning};
use mosaic::Image;

impl ReadImageFileOp {
    /// Execute the file I/O operation
    pub(in crate::file_io::operations) fn execute(self, logger: &Logger) {
        self.result
            .send(
                Image::load(&self.path)
                    .map(|image| {
                        debug!(logger, "Read image from \"{}\"", self.path.display());
                        image
                    })
                    .map_err(|error| {
                        warning!(
                            logger,
                            "Unable to read from \"{}\" - {}",
                            self.path.display(),
                            error
                        );
                        new_error!(
                            "unable to read from \"{}\" - {}",
                            self.path.display(),
                            error,
                        )
                    }),
            )
            .unwrap();
    }
}
