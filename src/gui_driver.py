import sys

from PySide6.QtWidgets import QApplication

from gui.main_window import MainWindow


def gui_start():
    app = QApplication.instance()
    if app is None:
        app = QApplication(sys.argv)
    # Windows otherwise draws combo text twice under a stylesheet.
    app.setStyle("Fusion")
    window = MainWindow()
    window.show()
    sys.exit(app.exec())


if __name__ == "__main__":
    gui_start()
