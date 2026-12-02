"""PySide6 window for choosing an upscale job and running it."""

import logging
import os
import traceback

import yaml
from PySide6.QtCore import QObject, QSize, Qt, QThread, Signal
from PySide6.QtGui import QFont
from PySide6.QtWidgets import (
    QApplication,
    QButtonGroup,
    QComboBox,
    QFileDialog,
    QGridLayout,
    QGroupBox,
    QHBoxLayout,
    QLabel,
    QMainWindow,
    QPlainTextEdit,
    QProgressBar,
    QPushButton,
    QSizePolicy,
    QVBoxLayout,
    QWidget,
)

from dandere2x import Dandere2x
from dandere2x.dandere2x_service_request import (
    Dandere2xServiceRequest,
    ProcessingType,
    UpscalingEngineType,
)
from dandere2x.dandere2xlib.utils.dandere2x_utils import (
    download_and_extract_externals,
    get_operating_system,
)

ENGINES = (
    ("Waifu2x-Caffe", "caffe"),
    ("Waifu2x-Vulkan", "vulkan"),
    ("RealSR", "realsr_ncnn_vulkan"),
    ("Waifu2x-Converter-Cpp", "converter_cpp"),
)
PROCESSES = (
    ("Single process", "singleprocess"),
    ("Multi process", "multiprocess"),
)
ALL_SCALES = (1, 2, 3, 4)
ALLOWED_SCALES = {
    "vulkan": (1, 2, 4),
    "realsr_ncnn_vulkan": (4,),
}
ENGINE_HINTS = {
    "vulkan": "Waifu2x-Vulkan does not support 3x.",
    "realsr_ncnn_vulkan": "RealSR only supports 4x.",
}
QUALITIES = ("95", "96", "97", "98", "99", "100")
BLOCK_SIZES = ("10", "15", "20", "30", "40", "60")
VIDEO_MODE = 0
FOLDER_MODE = 1

BLOCK_SIZE_TIP = (
    "The block size Dandere2x will use in computing blocks. "
    "If the input resolution does not evenly divide the block size, "
    "Dandere2x resizes the video so the dimensions are compatible."
)
QUALITY_TIP = (
    "The amount of loss occurred when attempting to preserve blocks between frames. "
    "The developer recommends 95-99."
)
PROCESS_TIP = "Multi-processing is highly experimental and consumes a lot of system resources."
FOLDER_TIP = (
    "Upscale every file in the input folder and write results into the output folder. "
    "Files are not checked to be videos."
)
EXTERNALS_TIP = (
    "Download the external binaries (such as waifu2x-ncnn-vulkan, ffmpeg) to use for dandere2x. "
    "You only need to do this once."
)

STYLESHEET = """
QMainWindow, QWidget#central {
    background: #3e424b;
    color: #f2f3f5;
}
QGroupBox {
    background: #4a4e58;
    border: 1px solid #5e6470;
    border-radius: 8px;
    margin-top: 6px;
    padding: 26px 12px 12px 12px;
    font-weight: 400;
}
QGroupBox::title {
    subcontrol-origin: padding;
    subcontrol-position: top left;
    left: 12px;
    top: 6px;
    padding: 0 2px;
    color: #d5d8e0;
    font-weight: 600;
    background: transparent;
}
QLabel {
    color: #e8eaee;
    background: transparent;
    font-weight: 400;
}
QLabel#hint {
    color: #b7bcc6;
}
QLabel#path[empty="true"] {
    color: #9aa1ad;
}
QLabel#status[kind="idle"] { color: #c5cad3; }
QLabel#status[kind="ready"] { color: #f2f3f5; }
QLabel#status[kind="run"] { color: #fad201; }
QLabel#status[kind="ok"] { color: #3ddc6a; }
QLabel#status[kind="error"] { color: #ff7b7b; }
QComboBox, QPlainTextEdit {
    background: #353941;
    color: #f2f3f5;
    border: 1px solid #6a707c;
    border-radius: 4px;
    padding: 4px 8px;
    font-weight: 400;
    selection-background-color: #2f6f9e;
}
QComboBox {
    min-height: 28px;
}
QComboBox::drop-down {
    border: none;
    width: 22px;
}
QComboBox QAbstractItemView {
    background: #353941;
    color: #f2f3f5;
    selection-background-color: #2f6f9e;
    outline: 0;
}
QPushButton {
    background: #5c6370;
    color: white;
    border: none;
    border-radius: 4px;
    padding: 4px 12px;
    font-weight: 400;
    min-height: 28px;
}
QPushButton:hover {
    background: #6c7482;
}
QPushButton:checked {
    background: #2f6f9e;
    color: white;
}
QPushButton:disabled {
    background: #454b55;
    color: #8d939e;
}
QPushButton#primary {
    background: #2f9e5a;
    font-weight: 600;
    padding: 8px 22px;
}
QPushButton#primary:hover {
    background: #38b368;
}
QPushButton#primary:disabled {
    background: #3d5c49;
    color: #9aa89f;
}
QProgressBar {
    background: #353941;
    border: none;
    border-radius: 3px;
    min-height: 18px;
    max-height: 18px;
    text-align: center;
    color: #f2f3f5;
    font-weight: 400;
}
QProgressBar::chunk {
    background: #3c9d6e;
    border-radius: 3px;
}
QToolTip {
    background: #2c3038;
    color: #f2f3f5;
    border: 1px solid #6a707c;
    padding: 4px;
}
QScrollBar:vertical {
    background: transparent;
    width: 10px;
    margin: 0;
}
QScrollBar::handle:vertical {
    background: #6a7180;
    border-radius: 4px;
    min-height: 24px;
}
QScrollBar::add-line:vertical, QScrollBar::sub-line:vertical {
    height: 0;
    background: transparent;
}
"""


class ElidedLabel(QLabel):
    """Label that keeps a long path in the tooltip and draws the middle-elided form."""

    def __init__(self, empty_text, parent=None):
        super().__init__(parent)
        self._full_text = ""
        self._empty_text = empty_text
        self.setObjectName("path")
        self.setMinimumWidth(80)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
        self._show(empty_text, empty=True)

    def sizeHint(self):
        return QSize(160, super().sizeHint().height())

    def minimumSizeHint(self):
        return QSize(80, super().minimumSizeHint().height())

    def set_empty_text(self, text):
        self._empty_text = text
        if not self._full_text:
            self._show(text, empty=True)

    def set_full_text(self, text):
        self._full_text = text or ""
        self._refresh()

    def resizeEvent(self, event):
        super().resizeEvent(event)
        self._refresh()

    def _refresh(self):
        if not self._full_text:
            self._show(self._empty_text, empty=True)
            return
        width = max(1, self.contentsRect().width())
        elided = self.fontMetrics().elidedText(self._full_text, Qt.TextElideMode.ElideMiddle, width)
        self.setToolTip(self._full_text)
        self._show(elided, empty=False)

    def _show(self, text, empty):
        if self.text() != text:
            super().setText(text)
        if self.property("empty") != empty:
            self.setProperty("empty", empty)
            self.style().unpolish(self)
            self.style().polish(self)
        if empty:
            self.setToolTip("")


class LogEmitter(QObject):
    message = Signal(str)


class ProgressRelay(QObject):
    """Carries frame progress from the status thread onto the GUI thread."""

    progressed = Signal(int, int, int, str)


class QtLogHandler(logging.Handler):
    """Forward log records to the window. One record is shown once even if several loggers see it."""

    def __init__(self, emitter):
        super().__init__()
        self.emitter = emitter
        self.setFormatter(logging.Formatter("%(asctime)s %(levelname)s %(filename)s: %(message)s", datefmt="%H:%M:%S"))

    def emit(self, record):
        if getattr(record, "_d2x_gui", False):
            return
        record._d2x_gui = True
        try:
            message = self.format(record)
            self.emitter.message.emit(message)
        except RuntimeError:
            pass
        except Exception:
            self.handleError(record)


_GUI_HANDLER = None


def install_gui_log_handler(emitter):
    """Attach one handler to current and future loggers. Safe to call more than once."""
    global _GUI_HANDLER
    if _GUI_HANDLER is not None:
        return

    handler = QtLogHandler(emitter)
    _GUI_HANDLER = handler
    root = logging.getLogger()
    root.addHandler(handler)

    class _GuiLogger(logging.getLoggerClass()):
        def __init__(self, name, level=logging.NOTSET):
            super().__init__(name, level)
            if handler not in self.handlers:
                self.addHandler(handler)

    logging.setLoggerClass(_GuiLogger)
    for logger in list(logging.Logger.manager.loggerDict.values()):
        if isinstance(logger, logging.Logger) and handler not in logger.handlers:
            logger.addHandler(handler)


class UpscaleWorker(QThread):
    failed = Signal(str)
    succeeded = Signal()

    def __init__(self, service_request, parent=None):
        super().__init__(parent)
        self.service_request = service_request

    def run(self):
        try:
            self.service_request.make_workspace()
            session = Dandere2x(self.service_request)
            session.start()
            session.join()
            self.succeeded.emit()
        except Exception:
            logging.getLogger("dandere2x.gui").error("Upscale failed\n%s", traceback.format_exc())
            self.failed.emit("Upscale failed. See log.")


class DownloadWorker(QThread):
    failed = Signal(str)
    succeeded = Signal()

    def run(self):
        try:
            download_and_extract_externals(os.getcwd())
            self.succeeded.emit()
        except Exception:
            logging.getLogger("dandere2x.gui").error("Download failed\n%s", traceback.format_exc())
            self.failed.emit("Could not download externals. See log.")


class MainWindow(QMainWindow):
    def __init__(self):
        super().__init__()
        app = QApplication.instance()
        if app is not None:
            app.setStyle("Fusion")
        self.setWindowTitle("Dandere2x")
        self.setFont(QFont("Segoe UI", 10))

        self.input_file = ""
        self.output_file = ""
        self.use_default_name = True
        self._folder_mode = False
        self._busy = False
        self._worker = None

        self._log_emitter = LogEmitter(self)
        self._progress_relay = ProgressRelay(self)
        self._progress_relay.progressed.connect(self._on_frame_progress)
        self._file_progress = {}
        install_gui_log_handler(self._log_emitter)
        self._log = logging.getLogger("dandere2x.gui")
        self._log.setLevel(logging.INFO)

        central = QWidget()
        central.setObjectName("central")
        self.setCentralWidget(central)
        root = QVBoxLayout(central)
        root.setContentsMargins(16, 12, 16, 12)
        root.setSpacing(10)

        root.addWidget(self._build_source())
        root.addWidget(self._build_engine())
        root.addWidget(self._build_settings())
        root.addWidget(self._build_run())
        root.addWidget(self._build_log(), 1)

        self.setStyleSheet(STYLESHEET)
        self._log_emitter.message.connect(self._append_log)
        self._apply_scale_limits()
        self._refresh_ready_state()
        hint = self.centralWidget().minimumSizeHint()
        self.setMinimumSize(max(760, hint.width()), hint.height())
        self.resize(max(820, self.minimumWidth()), self.minimumHeight())

    def _build_source(self):
        box = QGroupBox("Source")
        self.source_group = box
        layout = QVBoxLayout(box)
        layout.setSpacing(8)

        self.video_button = QPushButton("Video")
        self.folder_button = QPushButton("Folder")
        for button in (self.video_button, self.folder_button):
            button.setCheckable(True)
            button.setMinimumWidth(88)
        self.video_button.setChecked(True)
        self.folder_button.setToolTip(FOLDER_TIP)
        self.mode_group = QButtonGroup(self)
        self.mode_group.setExclusive(True)
        self.mode_group.addButton(self.video_button, VIDEO_MODE)
        self.mode_group.addButton(self.folder_button, FOLDER_MODE)
        self.mode_group.idClicked.connect(self._on_mode_changed)

        mode_row = QHBoxLayout()
        mode_row.addWidget(self.video_button)
        mode_row.addWidget(self.folder_button)
        mode_row.addStretch(1)
        layout.addLayout(mode_row)

        self.input_path = ElidedLabel("No video selected")
        self.output_path = ElidedLabel("No output selected")
        self.input_button = QPushButton("Browse")
        self.output_button = QPushButton("Browse")
        self.input_button.clicked.connect(self._browse_input)
        self.output_button.clicked.connect(self._browse_output)
        layout.addLayout(self._path_row("Input", self.input_path, self.input_button))
        layout.addLayout(self._path_row("Output", self.output_path, self.output_button))
        return self._fixed_section(box)

    def _build_engine(self):
        box = QGroupBox("Engine")
        self.engine_group = box
        grid = QGridLayout(box)
        grid.setHorizontalSpacing(10)
        grid.setVerticalSpacing(8)
        grid.setColumnStretch(1, 1)
        grid.setColumnStretch(3, 1)

        self.engine_box = QComboBox()
        for label, engine_id in ENGINES:
            self.engine_box.addItem(label, engine_id)
        self.engine_box.setCurrentIndex(self.engine_box.findData("vulkan"))
        self.engine_box.currentIndexChanged.connect(self._on_engine_changed)

        self.process_box = QComboBox()
        for label, process_id in PROCESSES:
            self.process_box.addItem(label, process_id)
        self.process_box.setToolTip(PROCESS_TIP)

        grid.addWidget(QLabel("Engine"), 0, 0)
        grid.addWidget(self.engine_box, 0, 1)
        grid.addWidget(QLabel("Process"), 0, 2)
        grid.addWidget(self.process_box, 0, 3)

        self.scale_group = QButtonGroup(self)
        self.scale_group.setExclusive(True)
        scale_row = QHBoxLayout()
        scale_row.setSpacing(6)
        for scale in ALL_SCALES:
            button = QPushButton("%sx" % scale)
            button.setCheckable(True)
            button.setMinimumWidth(52)
            self.scale_group.addButton(button, scale)
            scale_row.addWidget(button)
            if scale == 2:
                button.setChecked(True)
        scale_row.addStretch(1)
        self.scale_group.idClicked.connect(self._on_option_changed)
        grid.addWidget(QLabel("Scale"), 1, 0)
        grid.addLayout(scale_row, 1, 1, 1, 3)

        self.denoise_group = QButtonGroup(self)
        self.denoise_group.setExclusive(True)
        denoise_row = QHBoxLayout()
        denoise_row.setSpacing(6)
        for level in (0, 1, 2, 3):
            button = QPushButton(str(level))
            button.setCheckable(True)
            button.setMinimumWidth(52)
            self.denoise_group.addButton(button, level)
            denoise_row.addWidget(button)
            if level == 3:
                button.setChecked(True)
        denoise_row.addStretch(1)
        self.denoise_group.idClicked.connect(self._on_option_changed)
        grid.addWidget(QLabel("Denoise"), 2, 0)
        grid.addLayout(denoise_row, 2, 1, 1, 3)

        self.engine_hint = QLabel("All scale factors are available.")
        self.engine_hint.setObjectName("hint")
        self.engine_hint.setWordWrap(True)
        grid.addWidget(self.engine_hint, 3, 1, 1, 3)
        return self._fixed_section(box)

    def _build_settings(self):
        box = QGroupBox("Settings")
        self.settings_group = box
        row = QHBoxLayout(box)
        row.setSpacing(10)

        self.quality_box = QComboBox()
        self.quality_box.addItems(QUALITIES)
        self.quality_box.setCurrentText("98")
        self.quality_box.setToolTip(QUALITY_TIP)
        self.quality_box.currentIndexChanged.connect(self._on_option_changed)

        self.block_box = QComboBox()
        self.block_box.addItems(BLOCK_SIZES)
        self.block_box.setCurrentText("20")
        self.block_box.setToolTip(BLOCK_SIZE_TIP)
        self.block_box.currentIndexChanged.connect(self._on_option_changed)

        quality_label = QLabel("Image quality")
        quality_label.setToolTip(QUALITY_TIP)
        block_label = QLabel("Block size")
        block_label.setToolTip(BLOCK_SIZE_TIP)
        row.addWidget(quality_label)
        row.addWidget(self.quality_box, 1)
        row.addSpacing(12)
        row.addWidget(block_label)
        row.addWidget(self.block_box, 1)
        return self._fixed_section(box)

    def _build_run(self):
        box = QGroupBox("Run")
        layout = QVBoxLayout(box)
        layout.setSpacing(8)

        self.download_button = QPushButton("Download externals")
        self.download_button.setToolTip(EXTERNALS_TIP)
        self.download_button.clicked.connect(self._start_download)
        self.upscale_button = QPushButton("Upscale")
        self.upscale_button.setObjectName("primary")
        self.upscale_button.clicked.connect(self._start_upscale)

        buttons = QHBoxLayout()
        buttons.addWidget(self.download_button)
        buttons.addStretch(1)
        buttons.addWidget(self.upscale_button)
        layout.addLayout(buttons)

        self.status_label = QLabel("Select an input and an output to upscale.")
        self.status_label.setObjectName("status")
        self.status_label.setProperty("kind", "idle")
        self.status_label.setWordWrap(True)
        layout.addWidget(self.status_label)

        self.progress = QProgressBar()
        self.progress.setRange(0, 100)
        self.progress.setValue(0)
        self.progress.setFormat("%p%")
        self.progress.setTextVisible(True)
        layout.addWidget(self.progress)
        return self._fixed_section(box)

    def _build_log(self):
        box = QGroupBox("Log")
        layout = QVBoxLayout(box)
        self.log_view = QPlainTextEdit()
        self.log_view.setReadOnly(True)
        self.log_view.setPlaceholderText("Log output appears here.")
        self.log_view.setMaximumBlockCount(4000)
        log_font = QFont("Consolas", 9)
        log_font.setStyleHint(QFont.StyleHint.Monospace)
        self.log_view.setFont(log_font)
        self.log_view.setMinimumHeight(96)
        layout.addWidget(self.log_view)
        box.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Expanding)
        return box

    def _fixed_section(self, box):
        box.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Minimum)
        return box

    @staticmethod
    def _path_row(title, label, button):
        row = QHBoxLayout()
        row.setSpacing(8)
        caption = QLabel(title)
        caption.setFixedWidth(52)
        button.setFixedWidth(88)
        row.addWidget(caption)
        row.addWidget(label, 1)
        row.addWidget(button)
        return row

    def _on_mode_changed(self, mode_id):
        if self._busy:
            return
        self._folder_mode = mode_id == FOLDER_MODE
        self.input_file = ""
        self.output_file = ""
        self.use_default_name = True
        self.input_path.set_empty_text("No folder selected" if self._folder_mode else "No video selected")
        self.input_path.set_full_text("")
        self.output_path.set_full_text("")
        self._refresh_ready_state()

    def _on_engine_changed(self):
        self._apply_scale_limits()
        self._on_option_changed()

    def _on_option_changed(self, *_args):
        if self._busy:
            return
        self._refresh_default_output()
        self._refresh_ready_state()

    def _apply_scale_limits(self):
        engine = self.engine_box.currentData()
        allowed = ALLOWED_SCALES.get(engine, ALL_SCALES)
        for button in self.scale_group.buttons():
            button.setEnabled(self.scale_group.id(button) in allowed)
        if self.scale_group.checkedId() not in allowed:
            target = 2 if 2 in allowed else max(allowed)
            target_button = self.scale_group.button(target)
            if target_button is not None:
                target_button.setChecked(True)
        self.engine_hint.setText(ENGINE_HINTS.get(engine, "All scale factors are available."))

    def _browse_input(self):
        start = self._dialog_start()
        if self._folder_mode:
            path = QFileDialog.getExistingDirectory(self, "Select Input Folder", start)
        else:
            path, _selected = QFileDialog.getOpenFileName(self, "Select Video", start)
        if not path:
            return
        self.input_file = path
        self.input_path.set_full_text(path)
        self._refresh_default_output()
        self._refresh_ready_state()

    def _browse_output(self):
        start = self.output_file or self._dialog_start()
        if self._folder_mode:
            path = QFileDialog.getExistingDirectory(self, "Select Output Folder", start)
        else:
            path, _selected = QFileDialog.getSaveFileName(
                self, "Select Output", start, "Video (*.mkv *.mp4 *.gif)"
            )
        if not path:
            return
        self.output_file = path
        self.use_default_name = False
        self.output_path.set_full_text(path)
        self._refresh_ready_state()

    def _dialog_start(self):
        if self.input_file:
            if os.path.isdir(self.input_file):
                return self.input_file
            return os.path.dirname(self.input_file)
        return os.getcwd()

    def _refresh_default_output(self):
        if not self.input_file or not self.use_default_name:
            return
        self.output_file = self._default_output(self.input_file)
        self.output_path.set_full_text(self.output_file)

    def _default_output(self, input_path):
        tag = "[%s][s%s][n%s][b%s][q%s]" % (
            self.engine_box.currentData(),
            self.scale_group.checkedId(),
            self.denoise_group.checkedId(),
            self.block_box.currentText(),
            self.quality_box.currentText(),
        )
        if self._folder_mode:
            parent, name = os.path.split(os.path.normpath(input_path))
            return os.path.join(parent, name + "_" + tag)
        parent, name = os.path.split(input_path)
        stem = name.split(".")[0]
        extension = ".gif" if input_path.endswith(".gif") else ".mkv"
        return os.path.join(parent, stem + "_" + tag + extension)

    def _refresh_ready_state(self):
        if self._busy:
            return
        ready = bool(self.input_file) and bool(self.output_file)
        self.upscale_button.setEnabled(ready)
        self.progress.setRange(0, 100)
        self.progress.setValue(0)
        if ready:
            self._set_status("Ready to upscale.", "ready")
        else:
            self._set_status("Select an input and an output to upscale.", "idle")

    def _start_upscale(self):
        if self._busy or not self.input_file or not self.output_file:
            return
        config_path = os.path.join("config_files", "output_options.yaml")
        try:
            with open(config_path, "r") as handle:
                output_config = yaml.safe_load(handle)
        except OSError:
            self._log.exception("Could not read %s", config_path)
            self._set_status("Could not read output options. See log.", "error")
            return
        if not isinstance(output_config, dict):
            self._log.error("%s did not contain a mapping.", config_path)
            self._set_status("Output options file is empty. See log.", "error")
            return

        input_file = self._normalize(self.input_file)
        output_file = self._normalize(self.output_file)
        self._watch_logger(input_file)
        request = Dandere2xServiceRequest(
            input_file=input_file,
            output_file=output_file,
            workspace="./workspace/gui",
            block_size=int(self.block_box.currentText()),
            denoise_level=self.denoise_group.checkedId(),
            quality_minimum=int(self.quality_box.currentText()),
            scale_factor=self.scale_group.checkedId(),
            output_options=output_config,
            name="Gui Call",
            processing_type=ProcessingType.from_str(self.process_box.currentData()),
            upscale_engine=UpscalingEngineType.from_str(self.engine_box.currentData()),
        )
        self._log.info("Starting upscale: %s", input_file)
        self._file_progress = {}
        self._listen_for_progress()
        self._set_busy(True, "Upscaling in progress.", determinate=True)
        self._worker = UpscaleWorker(request, self)
        self._worker.succeeded.connect(self._on_upscale_succeeded)
        self._worker.failed.connect(self._on_job_failed)
        self._worker.finished.connect(self._on_worker_finished)
        self._worker.start()

    def _start_download(self):
        if self._busy:
            return
        self._log.info("Downloading externals.")
        self._set_busy(True, "Downloading externals...")
        self._worker = DownloadWorker(self)
        self._worker.succeeded.connect(self._on_download_succeeded)
        self._worker.failed.connect(self._on_job_failed)
        self._worker.finished.connect(self._on_worker_finished)
        self._worker.start()

    def _listen_for_progress(self):
        from dandere2x.dandere2x_service.core.status_thread import Status
        Status.progress_callback = self._report_progress

    def _stop_listening_for_progress(self):
        from dandere2x.dandere2x_service.core.status_thread import Status
        if Status.progress_callback is self._report_progress:
            Status.progress_callback = None

    def _report_progress(self, percent, frame, total, name):
        self._progress_relay.progressed.emit(int(percent), int(frame), int(total), str(name))

    def _on_frame_progress(self, percent, frame, total, name):
        if not self._busy:
            return
        self._file_progress[name] = percent
        overall = int(sum(self._file_progress.values()) / len(self._file_progress))
        self.progress.setRange(0, 100)
        self.progress.setValue(overall)
        if len(self._file_progress) == 1:
            self._set_status("Frame %s / %s (%s%%)" % (frame, total, percent), "run")
        else:
            self._set_status("Frame %s / %s (%s%% overall)" % (frame, total, overall), "run")

    def _set_busy(self, busy, status, determinate=False):
        self._busy = busy
        self.source_group.setEnabled(not busy)
        self.engine_group.setEnabled(not busy)
        self.settings_group.setEnabled(not busy)
        self.download_button.setEnabled(not busy)
        self.upscale_button.setEnabled((not busy) and bool(self.input_file) and bool(self.output_file))
        self._set_status(status, "run")
        if busy and determinate:
            self.progress.setRange(0, 100)
            self.progress.setValue(0)
        elif busy:
            self.progress.setRange(0, 0)

    def _on_upscale_succeeded(self):
        self.progress.setRange(0, 100)
        self.progress.setValue(100)
        self._set_status("Upscale complete.", "ok")

    def _on_download_succeeded(self):
        self.progress.setRange(0, 100)
        self.progress.setValue(100)
        self._set_status("Externals downloaded.", "ok")

    def _on_job_failed(self, message):
        self.progress.setRange(0, 100)
        self.progress.setValue(0)
        self._set_status(message, "error")

    def _on_worker_finished(self):
        was_indeterminate = self.progress.maximum() == 0
        self._stop_listening_for_progress()
        self._busy = False
        self.source_group.setEnabled(True)
        self.engine_group.setEnabled(True)
        self.settings_group.setEnabled(True)
        self.download_button.setEnabled(True)
        self.upscale_button.setEnabled(bool(self.input_file) and bool(self.output_file))
        if was_indeterminate:
            self.progress.setRange(0, 100)
            self.progress.setValue(0)
            if self.status_label.property("kind") == "run":
                self._set_status("Upscale failed. See log.", "error")

    def _watch_logger(self, name):
        if _GUI_HANDLER is None:
            return
        logger = logging.getLogger(name)
        logger.setLevel(logging.INFO)
        if _GUI_HANDLER not in logger.handlers:
            logger.addHandler(_GUI_HANDLER)

    def _append_log(self, message):
        self.log_view.appendPlainText(message)

    def _set_status(self, text, kind):
        self.status_label.setText(text)
        if self.status_label.property("kind") == kind:
            return
        self.status_label.setProperty("kind", kind)
        self.status_label.style().unpolish(self.status_label)
        self.status_label.style().polish(self.status_label)

    @staticmethod
    def _normalize(path):
        normalized = os.path.normpath(path)
        if get_operating_system() == "win32":
            normalized = normalized.replace("/", "\\")
        return normalized

    def closeEvent(self, event):
        if self._busy:
            event.ignore()
            return
        super().closeEvent(event)
